use super::{legacy_bare_specifier, legacy_selection_matches};

#[test]
fn legacy_package_selection_includes_public_subpaths_without_prefix_collisions() {
    for (selector, spec) in [
        ("example-legacy", "example-legacy"),
        ("example-legacy", "example-legacy/sub"),
        ("@scope/legacy", "@scope/legacy/sub"),
        ("example-legacy/sub", "example-legacy/sub/deep"),
    ] {
        assert!(
            legacy_selection_matches(selector, spec),
            "{selector}: {spec}"
        );
    }
    for (selector, spec) in [
        ("example-legacy", "example-legacy-extra"),
        ("example-legacy/sub", "example-legacy/submarine"),
        ("@scope", "@scope/legacy"),
        ("", "example-legacy"),
        ("./example-legacy", "./example-legacy"),
        ("C:", "C:/example-legacy"),
    ] {
        assert!(
            !legacy_selection_matches(selector, spec),
            "{selector}: {spec}"
        );
    }
}
#[test]
fn legacy_selection_strips_only_its_internal_namespace_queries() {
    for suffix in [
        crate::esm_cjs::NODE_QUERY,
        crate::esm_cjs::NS_QUERY,
        crate::esm_cjs::STAR_QUERY,
    ] {
        assert_eq!(
            legacy_bare_specifier(&format!("example-legacy/sub{suffix}")),
            "example-legacy/sub"
        );
    }
    assert_eq!(
        legacy_bare_specifier("example-legacy/sub?raw"),
        "example-legacy/sub?raw"
    );
}
