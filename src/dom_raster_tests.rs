use super::*;

#[test]
fn rejects_dynamic_and_resource_css_before_paint() {
    for css in [
        "@import 'x';",
        "div{background:url(x)}",
        "div{filter:blur(2px)}",
        "div{animation:spin 1s}",
        "div{color:r\\65 d}",
        "/*hidden*/div{color:red}",
        "div:popover-open{color:red}",
    ] {
        assert!(validate_css(css).is_err(), "{css}");
    }
    assert!(validate_css("div { width: 20px; height:10px; background:red }").is_ok());
}

#[test]
fn ordinary_fixture_is_frozen_and_unsupported_nodes_are_refused() {
    let tree = turbo_dom::Tree::parse("<!doctype html><div id='x'>before</div>");
    assert!(freeze_tree(&tree, tree.root()).unwrap().contains("before"));
    for html in [
        "<canvas></canvas>",
        "<body background='missing.png'></body>",
        "<input value='x'>",
        "<img src='x'>",
        "<style>div{color:red}</style>",
        "<iframe></iframe>",
        "<div style='color:red'></div>",
        "<svg></svg>",
        "<div popover>popover presentation is not serialized</div>",
    ] {
        let tree = turbo_dom::Tree::parse(html);
        assert!(freeze_tree(&tree, tree.root()).is_err(), "{html}");
    }
}

#[test]
fn viewport_limits_are_checked_before_renderer() {
    for (width, height) in [(0, 10), (10, 0), (4096, 4096), (u32::MAX, 2)] {
        assert!(paint("<div></div>", "", width, height).is_err());
    }
}

#[test]
fn deterministic_png_changes_with_frozen_css() {
    let html = "<!doctype html><html><head></head><body><div></div></body></html>";
    let red = "body{margin:0}div{width:20px;height:10px;background:red}";
    let blue = red.replace("red", "blue");
    let a = paint(html, red, 20, 10).unwrap();
    assert_eq!(&a[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(a, paint(html, red, 20, 10).unwrap());
    assert_ne!(a, paint(html, &blue, 20, 10).unwrap());
}

#[test]
fn frozen_input_and_tree_budgets_refuse_oversized_inputs() {
    assert!(check_size(&"x".repeat(MAX_BYTES + 1), "", 1, 1).is_err());
    assert!(check_size("", &"x".repeat(MAX_BYTES + 1), 1, 1).is_err());
    assert!(validate_budget(MAX_NODES + 1, 0).is_err());
    assert!(validate_budget(1, MAX_DEPTH + 1).is_err());
    let tree = turbo_dom::Tree::parse("<div></div>");
    let element = tree.children(tree.root())[0];
    assert!(freeze_tree(&tree, element).is_err());
}

fn idle_target() -> host::PresentedTarget {
    let tree = Tree::parse("<div></div>");
    let element = tree.children(tree.root())[0];
    host::PresentedTarget {
        element,
        css_animation_names: Vec::new(),
        establishes_stacking_context: false,
        presentation: host::PresentedTargetState::Certified {
            animation: Vec::new(),
            transition: Vec::new(),
        },
        effects: vec![host::CssEffectLifecycle {
            identity: 1,
            name: String::new(),
            kind: host::CssEffectKind::Script,
            play_state: "idle".into(),
            phase: host::CssEffectPhase::Idle,
            pending: false,
            contributes: false,
            fill: "none".into(),
            finite: true,
            replaced: false,
            script_modified: false,
            completed_non_filling: false,
        }],
    }
}

#[test]
fn canceled_bookkeeping_is_static_but_active_pending_and_filling_are_not() {
    let idle = idle_target();
    assert!(static_target(&idle));
    let mut empty = idle.clone();
    empty.effects.clear();
    assert!(static_target(&empty));
    let mut active = idle.clone();
    active.effects[0].phase = host::CssEffectPhase::Active;
    active.effects[0].play_state = "running".into();
    assert!(!static_target(&active));
    let mut filling = idle.clone();
    filling.effects[0].phase = host::CssEffectPhase::After;
    filling.effects[0].fill = "forwards".into();
    filling.effects[0].contributes = true;
    assert!(!static_target(&filling));
    filling.effects[0].contributes = false;
    assert!(!static_target(&filling));
    let mut pending = idle.clone();
    pending.effects[0].pending = true;
    assert!(!static_target(&pending));
    let mut paused = idle;
    paused.effects[0].play_state = "paused".into();
    assert!(!static_target(&paused));
}

#[test]
fn presentation_unknown_properties_names_and_context_refuse_capture() {
    let mut target = idle_target();
    target.presentation = host::PresentedTargetState::Unknown {
        properties: Vec::new(),
    };
    assert!(!static_target(&target));
    target = idle_target();
    target.css_animation_names.push("spin".into());
    assert!(!static_target(&target));
    target = idle_target();
    target.establishes_stacking_context = true;
    assert!(!static_target(&target));
    for transition in [false, true] {
        target = idle_target();
        let property = host::PresentedProperty {
            name: "opacity".into(),
            value: "0.5".into(),
        };
        let host::PresentedTargetState::Certified {
            animation,
            transition: transitions,
        } = &mut target.presentation
        else {
            unreachable!()
        };
        if transition {
            transitions.push(property);
        } else {
            animation.push(property);
        }
        assert!(!static_target(&target));
    }
}

#[test]
fn serialization_that_repairs_live_paragraph_parentage_is_refused() {
    let mut tree = Tree::parse("");
    let body = tree.query_selector_all("body")[0];
    let paragraph = tree.create_element("p");
    let child = tree.create_element("div");
    tree.append_child(paragraph, child);
    tree.append_child(body, paragraph);
    assert_eq!(tree.children(paragraph), vec![child]);
    let error = freeze_tree(&tree, tree.root()).unwrap_err();
    assert!(error.contains("roundtrip"), "{error}");
}

#[test]
fn serialization_that_foster_parents_a_live_table_child_is_refused() {
    let mut tree = Tree::parse("");
    let body = tree.query_selector_all("body")[0];
    let table = tree.create_element("table");
    let child = tree.create_element("div");
    tree.append_child(table, child);
    tree.append_child(body, table);
    assert_eq!(tree.children(table), vec![child]);
    let error = freeze_tree(&tree, tree.root()).unwrap_err();
    assert!(error.contains("roundtrip"), "{error}");
}

#[test]
fn valid_live_created_container_text_and_attributes_roundtrip() {
    let mut tree = Tree::parse("<!doctype html>");
    let body = tree.query_selector_all("body")[0];
    let article = tree.create_element("article");
    tree.set_attribute(article, "class", "card");
    let text = tree.create_text_node("A < B & C");
    tree.append_child(article, text);
    tree.append_child(body, article);
    let html = freeze_tree(&tree, tree.root()).unwrap();
    assert!(html.contains("class=\"card\""));
    assert!(html.contains("A &lt; B &amp; C"));
}

#[test]
fn removing_doctype_without_changing_live_mode_is_refused() {
    let mut tree = Tree::parse("<!doctype html><div></div>");
    let root = tree.root();
    let doctype = tree
        .children(root)
        .into_iter()
        .find(|node| tree.node_type(*node) == NodeType::Doctype)
        .unwrap();
    tree.remove_child(root, doctype);
    assert_eq!(tree.compat_mode(), "CSS1Compat");
    let error = freeze_tree(&tree, root).unwrap_err();
    assert!(error.contains("roundtrip"), "{error}");
}

fn with_v8_scope(f: impl FnOnce(&mut v8::PinScope)) {
    crate::runner::init_v8();
    let isolate = &mut v8::Isolate::new(crate::runner::framework_snapshot().create_params());
    isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    f(&mut v8::ContextScope::new(scope, context));
}

fn eval<'s>(scope: &mut v8::PinScope<'s, '_>, text: &str) -> v8::Local<'s, v8::Value> {
    let text = v8::String::new(scope, text).unwrap();
    v8::Script::compile(scope, text, None)
        .unwrap()
        .run(scope)
        .unwrap()
}

#[test]
fn private_capture_fields_cannot_be_missing_or_inherited() {
    with_v8_scope(|scope| {
        let object = v8::Object::new(scope);
        assert!(private_field(scope, object, "cssHost")
            .unwrap_err()
            .contains("interface unavailable"));
        let prototype = v8::Object::new(scope);
        let key = v8::String::new(scope, "cssHost").unwrap();
        let value = v8::Object::new(scope);
        assert_eq!(prototype.set(scope, key.into(), value.into()), Some(true));
        assert_eq!(object.set_prototype(scope, prototype.into()), Some(true));
        assert!(private_field(scope, object, "cssHost")
            .unwrap_err()
            .contains("interface unavailable"));
    });
}

struct ResetBrowser;
impl Drop for ResetBrowser {
    fn drop(&mut self) {
        turbo_dom_browser_env::browser_env::reset();
    }
}

#[test]
fn blocked_authored_style_different_from_applied_cssom_refuses_capture() {
    with_v8_scope(|scope| {
        turbo_dom_browser_env::browser_env::install_with_html(
            scope,
            "<!doctype html><div id=x></div>",
        );
        let _reset = ResetBrowser;
        let deny = v8::Local::<v8::Function>::try_from(eval(scope, "(()=>false)")).unwrap();
        turbo_dom_browser_env::browser_env::install_css_policy(scope, deny);
        let applied = eval(scope, "document.getElementById('x').setAttribute('style','color:red');document.getElementById('x').style.color === ''");
        assert!(applied.is_true());
        let document = eval(scope, "document");
        let error = freeze(scope, document).unwrap_err();
        assert!(error.contains("CSSOM inline overrides"), "{error}");
    });
}

#[test]
fn painter_validates_html_even_without_a_document_freeze() {
    for html in [
        "<img src='file:///missing-review-resource.png'>",
        "<div style='color:red'></div>",
        "<div popover>popup</div>",
    ] {
        assert!(paint(html, "", 2, 2).unwrap_err().contains("unsupported"));
    }
    let wide = "<div></div>".repeat(MAX_NODES + 1);
    let deep = format!(
        "{}x{}",
        "<div>".repeat(MAX_DEPTH + 1),
        "</div>".repeat(MAX_DEPTH + 1)
    );
    for html in [wide, deep] {
        assert!(paint(&html, "", 2, 2).unwrap_err().contains("node/depth"));
    }
}
