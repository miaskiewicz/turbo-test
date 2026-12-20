//! Real source-map coordinate and coverage-record contracts; no V8 isolate needed.
use super::*;
use crate::coverage;
use serde_json::json;

fn map(name: &str, mappings: &str, content: &str) -> Value {
    json!({"version":3,"sources":[path(name).to_string_lossy().to_string()],"sourcesContent":[content],"mappings":mappings})
}
fn payload(name: &str, mappings: &str, content: &str) -> Value {
    json!({"source":content,"map":map(name,mappings,content),"generatedMap":{"mappings":mappings}})
}
fn path(name: &str) -> PathBuf {
    std::env::temp_dir()
        .join("turbo-vue-coverage-unit")
        .join(name)
}

#[test]
fn projection_keeps_unmapped_boundaries_and_original_source_indices() {
    let value = json!({"sources":[path("Main.vue"),path("template.html")],
        "sourcesContent":["one\ntwo","external"],"mappings":"AAAA,K;ACAA"});
    let projection = Projection::new(&value).unwrap();
    assert_eq!(projection.position((0, 0)).unwrap().1, (0, 0));
    assert!(projection.position((0, 5)).is_none());
    assert!(projection.position((9, 0)).is_none());
    assert_eq!(
        projection.position((1, 0)).unwrap().0.path,
        path("template.html")
    );
    assert!(Projection::new(&map("unmapped.vue", "KAAA", "text"))
        .unwrap()
        .position((0, 0))
        .is_none());
}

#[test]
fn malformed_map_shapes_and_paths_are_explicit_errors() {
    for value in [
        json!({}),
        json!({"sources":[]}),
        json!({"sources":[],"sourcesContent":[]}),
        json!({"sources":["relative.vue"],"sourcesContent":["text"],"mappings":"AAAA"}),
        json!({"sources":[std::path::MAIN_SEPARATOR.to_string()],"sourcesContent":["text"],"mappings":"AAAA"}),
        json!({"sources":[7],"sourcesContent":["text"],"mappings":"AAAA"}),
        json!({"sources":["/absolute.vue"],"sourcesContent":[7],"mappings":"AAAA"}),
        json!({"sources":["/absolute.vue"],"sourcesContent":[],"mappings":"AAAA"}),
    ] {
        assert!(Projection::new(&value).is_err(), "{value}");
    }
}

#[test]
fn malformed_mapping_values_fail_closed() {
    for mappings in ["!", "AA", "g", "D", "ADAA", "AAAD", "ACAA", "AACA", "AAAC"] {
        assert!(
            Projection::new(&map("invalid.vue", mappings, "")).is_err(),
            "{mappings}"
        );
    }
    assert!(values("ggggggggggggggA").is_err());
    assert!(values("ggggggggggggggg").is_err());
    assert_eq!(values("AAAAA").unwrap(), vec![0, 0, 0, 0, 0]);
    assert_eq!(decode(";,;A", 0).unwrap().len(), 3);
}

#[test]
fn overflow_positions_are_errors() {
    let mut state = State {
        generated: i64::MAX,
        ..Default::default()
    };
    assert!(segment("C", &mut state, 1).is_err());
    let mut state = State {
        source: i64::MAX,
        ..Default::default()
    };
    assert!(original(&[0, 1, 0, 0], &mut state, 1).is_err());
    let mut state = State {
        line: i64::MAX,
        ..Default::default()
    };
    assert!(original(&[0, 0, 1, 0], &mut state, 1).is_err());
    let mut state = State {
        column: i64::MAX,
        ..Default::default()
    };
    assert!(original(&[0, 0, 0, 1], &mut state, 1).is_err());
}

#[test]
fn source_filters_keep_dependencies_and_test_files_out() {
    for name in ["/p/node_modules/pkg/x.js", "/p/x.test.vue", "/p/x.spec.vue"] {
        assert!(!source_allowed(Path::new(name)));
    }
    assert!(source_allowed(Path::new("/p/Component.vue")));
    assert!(!source_allowed(Path::new(std::path::MAIN_SEPARATOR_STR)));
    let projection = Projection::new(
        &json!({"sources":[path("node_modules/pkg/x.js")],"sourcesContent":["x"],"mappings":"AAAA"}),
    )
    .unwrap();
    assert!(projection.position((0, 0)).is_none());
}

#[test]
fn registry_requires_all_compiler_metadata_and_is_worker_local() {
    let file = path("registry.vue");
    assert!(compiled(&file).is_none());
    for value in [
        json!({}),
        json!({"source":"x"}),
        json!({"source":"x","generatedMap":{"mappings":"AAAA"}}),
    ] {
        assert!(register(&file, &value).is_err());
    }
    register(&file, &payload("registry.vue", "AAAA", "x")).unwrap();
    assert_eq!(compiled(&file).unwrap().source, "x");
    let other = file.clone();
    assert!(std::thread::spawn(move || compiled(&other).is_none())
        .join()
        .unwrap());
}

#[test]
fn projection_records_authored_lines_functions_branches_and_statements_only() {
    let file = path("record.vue");
    register(&file, &payload("record.vue", "AAAA,K", "const x = 1;")).unwrap();
    let meta = coverage::build_meta(&file, "const x = 1;", "<script>ignored</script>", 0).unwrap();
    lines(&meta, &[(0, 12, 3), (5, 12, 0)]);
    let projection = meta.vue.as_ref().unwrap();
    projection.function(Some((0, 0)), "choose", 2);
    projection.function(Some((0, 0)), "", 1);
    projection.function(Some((0, 6)), "generated", 2);
    projection.function(None, "unmapped", 2);
    let branch_meta = BranchCC {
        decision: (0, 0),
        arms: vec![(0, 0), (0, 1)],
        implicit_else: false,
    };
    branch(&file, &meta, &branch_meta, 0, 0, true, 2);
    branch(&file, &meta, &branch_meta, 99, 1, true, 0);
    statement(&file, &meta, (0, 0), 0, 3);
    statement(&file, &meta, (0, 6), 1, 0);
    let count = coverage::COV.lock().unwrap();
    assert_eq!(count.as_ref().unwrap()[&file][&1], 3);
    let functions = coverage::FN_COV.lock().unwrap();
    assert_eq!(functions.as_ref().unwrap()[&file].len(), 2);
    let branches = coverage::BR_COV.lock().unwrap();
    assert_eq!(branches.as_ref().unwrap()[&file].len(), 2);
    assert!(branches.as_ref().unwrap()[&file]
        .values()
        .any(|entry| entry.2 == 0));
}

#[test]
fn ordinary_sources_keep_original_record_ids_and_positions() {
    use base64::Engine;
    let file = path("ordinary.js");
    let data = base64::engine::general_purpose::STANDARD.encode(r#"{"mappings":"AAAA"}"#);
    let code = format!("const x=1;\n//# sourceMappingURL=data:application/json;base64,{data}");
    let meta = coverage::build_meta(&file, &code, "const x=1;", 0).unwrap();
    assert!(meta.vue.is_none());
    let branch_meta = BranchCC {
        decision: (3, 2),
        arms: vec![(3, 4)],
        implicit_else: false,
    };
    branch(&file, &meta, &branch_meta, 17, 0, true, 4);
    statement(&file, &meta, (7, 2), 23, 9);
    lines(&meta, &[]);
    assert_eq!(
        coverage::BR_COV.lock().unwrap().as_ref().unwrap()[&file][&(17, 0)],
        (4, true, 4)
    );
    assert_eq!(
        coverage::ST_COV.lock().unwrap().as_ref().unwrap()[&file][&23],
        (8, 9)
    );
}

#[test]
fn projected_range_sampling_prefers_nested_and_same_start_shorter_ranges() {
    let ranges = [
        ((0, 0), (0, 20), 1),
        ((0, 4), (0, 15), 2),
        ((0, 4), (0, 9), 3),
        ((0, 9), (0, 15), 0),
    ];
    assert_eq!(
        coverage::innermost(&ranges, (0, 5)).map(|entry| entry.2),
        Some(3)
    );
    assert_eq!(
        coverage::innermost(&ranges, (0, 10)).map(|entry| entry.2),
        Some(0)
    );
    assert!(coverage::innermost(&ranges, (0, 30)).is_none());
    assert!(coverage::innermost(&[], (0, 0)).is_none());
}

#[test]
fn source_sites_merge_the_same_authored_branch_across_components() {
    let file = path("shared-template.html");
    assert_eq!(
        site_id(&file, Site::Branch((2, 3), 2, false)),
        site_id(&file, Site::Branch((2, 3), 2, false))
    );
    assert_ne!(
        site_id(&file, Site::Statement((2, 3))),
        site_id(&file, Site::Branch((2, 3), 2, false))
    );
    assert_ne!(
        site_id(&file, Site::Branch((2, 3), 2, false)),
        site_id(&file, Site::Branch((2, 3), 2, true))
    );
}

#[test]
fn unused_components_project_zero_counts_without_generated_helpers() {
    let file = path("never.vue");
    let code = "function choose(value) { if(value) return 1; return 2; }";
    register(&file, &payload("never.vue", "AAAA", code)).unwrap();
    zero(&file, &compiled(&file).unwrap());
    assert!(coverage::COV.lock().unwrap().as_ref().unwrap()[&file]
        .values()
        .all(|&count| count == 0));
    assert!(coverage::BR_COV.lock().unwrap().as_ref().unwrap()[&file]
        .values()
        .all(|entry| !entry.1 && entry.2 == 0));
    assert!(coverage::FN_COV.lock().unwrap().as_ref().unwrap()[&file]
        .values()
        .all(|&count| count == 0));
    let hidden = path("never-generated.vue");
    let mut value = payload("never-generated.vue", "A", code);
    value["generatedMap"]["mappings"] = json!("AAAA");
    register(&hidden, &value).unwrap();
    zero(&hidden, &compiled(&hidden).unwrap());
    assert!(!coverage::COV
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .contains_key(&hidden));
}

#[test]
fn coverage_source_extensions_only_enable_vue_explicitly() {
    for extension in ["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"] {
        assert!(coverage::source_extension_with_vue(extension, false));
    }
    assert!(coverage::source_extension_with_vue("vue", true));
    assert!(!coverage::source_extension_with_vue("vue", false));
    assert!(!coverage::source_extension_with_vue("html", true));
}

#[test]
fn ignored_unexecuted_files_do_not_need_a_compiler() {
    let file = path("ignored-unexecuted.vue");
    coverage::mark_ignored(&file);
    assert!(coverage::inject_unexecuted_file(&file));
    let missing = path("missing-zero.js");
    assert!(coverage::inject_unexecuted_file(&missing));
}

#[test]
fn upper_bounds_and_all_vlq_overflow_paths_are_rejected() {
    let mut pending = (0, 64);
    assert!(advance(0, &mut pending).is_err());
    let mut pending = (0, 60);
    assert!(advance(16, &mut pending).is_err());
    let mut pending = (u64::MAX, 0);
    assert!(advance(1, &mut pending).is_err());
    let mut state = State {
        generated: u32::MAX as i64,
        ..Default::default()
    };
    assert!(generated_column(1, &mut state).is_err());
    for state in [
        State {
            line: u32::MAX as i64 + 1,
            ..Default::default()
        },
        State {
            column: u32::MAX as i64 + 1,
            ..Default::default()
        },
    ] {
        assert!(checked_position(&state, 1).is_err());
    }
}

#[test]
fn unmapped_branches_and_truncated_generated_rows_never_invent_hits() {
    let file = path("unmapped-branch.vue");
    let mut value = payload("unmapped-branch.vue", "AAAA,K", "const x = 1;");
    value["generatedMap"]["mappings"] = json!("AAAA;AAAA");
    register(&file, &value).unwrap();
    let meta = coverage::build_meta(&file, "const x = 1;", "original", 0).unwrap();
    lines(&meta, &[]);
    lines(&meta, &[(0, 12, 1)]);
    let generated = BranchCC {
        decision: (0, 6),
        arms: vec![(0, 7), (0, 8)],
        implicit_else: false,
    };
    branch(&file, &meta, &generated, 0, 0, true, 1);
    assert!(!coverage::BR_COV
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|files| files.contains_key(&file)));
    assert_eq!(
        coverage::COV.lock().unwrap().as_ref().unwrap()[&file].len(),
        1
    );
    assert!(Projection::new(&map("negative-line.vue", "AADA", "x")).is_err());
    assert!(values("").is_err());
}

#[test]
fn branch_location_search_is_bounded_to_the_condition_not_generated_bodies() {
    let projection = Projection::new(&map("condition.vue", "A,IAAA,M", "shown")).unwrap();
    let condition = BranchCC {
        decision: (0, 0),
        arms: vec![(0, 12), (0, 20)],
        implicit_else: false,
    };
    assert_eq!(projection.branch_position(&condition).unwrap().1, (0, 0));
    let generated = BranchCC {
        decision: (0, 0),
        arms: vec![(0, 3)],
        implicit_else: false,
    };
    assert!(projection.branch_position(&generated).is_none());
    let after = BranchCC {
        decision: (0, 11),
        arms: vec![(0, 13)],
        implicit_else: false,
    };
    assert!(projection.branch_position(&after).is_none());
    let no_later_arm = BranchCC {
        decision: (0, 0),
        arms: vec![(0, 0)],
        implicit_else: false,
    };
    assert!(projection.branch_position(&no_later_arm).is_none());
    let mapped = BranchCC {
        decision: (0, 5),
        arms: vec![(0, 12)],
        implicit_else: false,
    };
    assert!(projection.branch_position(&mapped).is_some());
}

#[test]
fn multi_line_condition_search_excludes_the_first_arm_position() {
    let projection = Projection::new(&map("multi-condition.vue", "A;AAAA", "x")).unwrap();
    assert!(projection.first_mapped((0, 0), (2, 0)).is_some());
    assert!(projection.first_mapped((0, 0), (1, 0)).is_none());
    assert!(projection.first_mapped((2, 0), (0, 0)).is_none());
}

#[test]
fn unused_vue_inventory_excludes_erased_type_declarations_only() {
    let source="declare function phantom():void; function actual(){return 1;} abstract class Base {abstract missing():void; present(){return 2;}}";
    let syntax = Path::new("component.vue.ts");
    let runtime = crate::coverage_branch::runtime_function_starts(syntax, source);
    assert!(!runtime
        .iter()
        .any(|entry| entry.1 == "phantom" || entry.1 == "missing"));
    assert!(runtime.iter().any(|entry| entry.1 == "actual"));
    assert!(runtime.iter().any(|entry| entry.1 == "present"));
    assert!(crate::coverage_branch::function_starts(syntax, source)
        .iter()
        .any(|entry| entry.1 == "phantom"));
}

#[test]
fn closing_brace_mapping_does_not_credit_an_unexecuted_template_token() {
    let file = path("closing-brace.vue");
    let mut value = payload("closing-brace.vue", "KAAA", "Z");
    value["source"] = json!("abcdeZ");
    value["generatedMap"]["mappings"] = json!("AAAA,KAAK;AAAA");
    register(&file, &value).unwrap();
    let meta = coverage::build_meta(&file, "abcdeZ\n}", "authored", 0).unwrap();
    lines(&meta, &[(0, 8, 1), (5, 6, 0)]);
    assert_eq!(
        coverage::COV.lock().unwrap().as_ref().unwrap()[&file][&1],
        0
    );
}

#[test]
fn unexecuted_vue_with_mode_disabled_never_starts_a_compiler() {
    let _mode = crate::vue::runtime_flag(Some("0"));
    let file = path("disabled-unexecuted.vue");
    assert!(coverage::inject_unexecuted_file(&file));
    assert!(!coverage::COV
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|files| files.contains_key(&file)));
}

#[test]
fn a_valid_function_offset_without_a_mapping_does_not_invent_source_coverage() {
    let file = path("function-without-map.js");
    let code = "function missing() {}\n//# sourceMappingURL=data:application/json;base64,eyJtYXBwaW5ncyI6IiJ9";
    let meta = coverage::build_meta(&file, code, "function missing() {}", 0).unwrap();
    assert!(meta.code_line(0).is_some());
    assert!(meta.genmap.is_empty());
    coverage::map_functions(&file, &meta, &[("missing".into(), 0, 1)]);
    assert!(!coverage::FN_COV
        .lock()
        .unwrap()
        .as_ref()
        .is_some_and(|files| files.contains_key(&file)));
}

#[test]
fn an_empty_include_list_stops_coverage_all_before_discovery() {
    const CHILD: &str = "TURBO_TEST_UNIT_EMPTY_COVERAGE_INCLUDE";
    if std::env::var(CHILD).as_deref() == Ok("isolated-child") {
        coverage::INCLUDE.lock().unwrap().clear();
        assert!(coverage::inject_unexecuted_files());
        assert!(coverage::INCLUDE.lock().unwrap().is_empty());
        return;
    }
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "coverage::vue::tests::an_empty_include_list_stops_coverage_all_before_discovery",
            "--nocapture",
        ])
        .env(CHILD, "isolated-child")
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    assert!(String::from_utf8_lossy(&child.stdout).contains("1 passed"));
}
