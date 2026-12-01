//! Explicitly enabled, restricted static fixture painting; no default-path work.
use turbo_dom::rtdom::{
    serialize::serialize_inner,
    tree::{AttributeData, NodeType},
};
use turbo_dom::{Handle, Tree};
use turbo_dom_browser_env::host_internals as host;

const MAX_BYTES: usize = 1_048_576;
const MAX_NODES: usize = 10_000;
const MAX_DEPTH: usize = 128;
const MAX_PIXELS: u64 = 4_194_304;

fn valid_axis(value: u32) -> bool {
    (1..=4096).contains(&value)
}

fn check_size(html: &str, css: &str, width: u32, height: u32) -> Result<(), String> {
    if html.len() > MAX_BYTES || css.len() > MAX_BYTES {
        return Err("DOM raster HTML/CSS exceeds 1 MiB budget".into());
    }
    if !valid_axis(width) || !valid_axis(height) {
        return Err("DOM raster viewport axes must be 1..4096".into());
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err("DOM raster pixel budget exceeded".into());
    }
    Ok(())
}

fn validate_css(css: &str) -> Result<(), String> {
    let css = css.to_ascii_lowercase();
    let forbidden = [
        "@",
        "\\",
        "/*",
        "(",
        "filter",
        "mask",
        "blend",
        "transform",
        "animation",
        "transition",
        ":hover",
        ":focus",
        ":active",
        ":visited",
        ":checked",
        ":target",
        ":popover-open",
    ];
    if forbidden.iter().any(|token| css.contains(token)) {
        return Err("DOM raster unsupported CSS resource, dynamic state or paint effect".into());
    }
    Ok(())
}

fn supported_element(tree: &Tree, node: Handle) -> bool {
    const TAGS: &[&str] = &[
        "html",
        "head",
        "body",
        "div",
        "span",
        "p",
        "main",
        "section",
        "article",
        "header",
        "footer",
        "nav",
        "aside",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "ul",
        "ol",
        "li",
        "dl",
        "dt",
        "dd",
        "strong",
        "em",
        "b",
        "i",
        "small",
        "pre",
        "code",
        "br",
        "hr",
        "blockquote",
        "table",
        "thead",
        "tbody",
        "tfoot",
        "tr",
        "td",
        "th",
    ];
    tree.namespace_uri(node) == Some("http://www.w3.org/1999/xhtml")
        && tree
            .local_name(node)
            .is_some_and(|name| TAGS.contains(&name))
        && tree.get_attribute(node, "style").is_none()
        && tree.get_attribute(node, "background").is_none()
        && tree.get_attribute(node, "popover").is_none()
}

fn validate_node(tree: &Tree, node: Handle) -> Result<(), String> {
    if tree.shadow_root(node).is_some() {
        return Err("DOM raster unsupported shadow root".into());
    }
    match tree.node_type(node) {
        NodeType::Element if supported_element(tree, node) => Ok(()),
        NodeType::Text | NodeType::Comment | NodeType::Document | NodeType::Doctype => Ok(()),
        _ => Err("DOM raster unsupported node, stylesheet, resource or live state".into()),
    }
}

fn freeze_tree(tree: &Tree, root: Handle) -> Result<String, String> {
    if tree.node_type(root) != NodeType::Document {
        return Err("DOM raster requires an HTML Document".into());
    }
    validate_capture_tree(tree, root)?;
    let html = serialize_inner(tree, root);
    check_size(&html, "", 1, 1)?;
    ensure_roundtrip(tree, root, &html)?;
    Ok(html)
}

fn validate_capture_tree(tree: &Tree, root: Handle) -> Result<(), String> {
    let mut pending = vec![(root, 0)];
    let mut visited = 0;
    while let Some((node, depth)) = pending.pop() {
        visited += 1;
        validate_budget(visited, depth)?;
        validate_node(tree, node)?;
        push_children(tree, node, depth + 1, visited, &mut pending)?;
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
struct RoundtripNode {
    depth: usize,
    kind: NodeType,
    namespace: Option<String>,
    prefix: Option<String>,
    name: Option<String>,
    attributes: Vec<AttributeData>,
    value: Option<String>,
}

fn roundtrip_nodes(tree: &Tree, root: Handle) -> Result<Vec<RoundtripNode>, String> {
    let mut pending = vec![(root, 0)];
    let mut records = Vec::new();
    while let Some((node, depth)) = pending.pop() {
        records.push(RoundtripNode {
            depth,
            kind: tree.node_type(node),
            namespace: tree.namespace_uri(node).map(str::to_owned),
            prefix: tree.prefix(node).map(str::to_owned),
            name: tree.local_name(node).map(str::to_owned),
            attributes: tree.attributes_namespaced(node),
            value: tree.node_value(node),
        });
        push_children(tree, node, depth + 1, records.len(), &mut pending)?;
    }
    Ok(records)
}

fn ensure_roundtrip(tree: &Tree, root: Handle, html: &str) -> Result<(), String> {
    // DOM mutation permits parentage the HTML parser would repair. Never paint that repaired scene.
    let parsed = Tree::parse(html);
    let same_mode = tree.compat_mode() == parsed.compat_mode();
    let same_markup = serialize_inner(&parsed, parsed.root()) == html;
    let same_nodes = roundtrip_nodes(tree, root)? == roundtrip_nodes(&parsed, parsed.root())?;
    if !same_mode || !same_markup || !same_nodes {
        return Err("DOM raster unsupported DOM topology/state changed by HTML roundtrip".into());
    }
    Ok(())
}

fn push_children(
    tree: &Tree,
    node: Handle,
    depth: usize,
    visited: usize,
    pending: &mut Vec<(Handle, usize)>,
) -> Result<(), String> {
    let mut child = tree.first_child(node);
    while let Some(handle) = child {
        validate_budget(visited + pending.len() + 1, depth)?;
        pending.push((handle, depth));
        child = tree.next_sibling(handle);
    }
    Ok(())
}

fn validate_budget(nodes: usize, depth: usize) -> Result<(), String> {
    if nodes > MAX_NODES || depth > MAX_DEPTH {
        return Err("DOM raster node/depth budget exceeded".into());
    }
    Ok(())
}

fn freeze<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<String, String> {
    let document = v8::Local::<v8::Object>::try_from(value)
        .map_err(|_| "DOM raster requires an HTML Document")?;
    let _document = host::enter_document_of(scope, document);
    let handle = host::handle_of(scope, document).ok_or("DOM raster requires an HTML Document")?;
    validate_document_handle(handle)?;
    validate_document_state(scope, document)?;
    if !host::cascade_policy(scope).inline_overrides.is_empty() {
        return Err("DOM raster unsupported CSSOM inline overrides".into());
    }
    host::with_tree(|tree| freeze_tree(tree, handle)).ok_or("DOM raster Document is unavailable")?
}

fn validate_document_handle(handle: Handle) -> Result<(), String> {
    if host::with_tree(|tree| handle == tree.root() && tree.node_type(handle) == NodeType::Document)
        != Some(true)
    {
        return Err("DOM raster requires an HTML Document".into());
    }
    Ok(())
}

fn private_field<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Result<v8::Local<'s, v8::Value>, String> {
    let key = v8::String::new(scope, name).ok_or("DOM raster private key unavailable")?;
    if object.has_own_property(scope, key.into()) != Some(true) {
        return Err("DOM raster private capture interface unavailable".into());
    }
    object
        .get(scope, key.into())
        .ok_or("DOM raster private capture interrupted".into())
}

fn private_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Result<v8::Local<'s, v8::Object>, String> {
    v8::Local::<v8::Object>::try_from(private_field(scope, object, name)?)
        .map_err(|_| "DOM raster CSS capture interface unavailable".into())
}

fn private_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Result<v8::Local<'s, v8::Function>, String> {
    v8::Local::<v8::Function>::try_from(private_field(scope, object, name)?)
        .map_err(|_| "DOM raster CSS capture method unavailable".into())
}

fn reject_adopted_sheets<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> Result<(), String> {
    let record = host::interface_record(scope, document)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or("DOM raster Document capture interface unavailable")?;
    let css_host = private_object(scope, record, "cssHost")?;
    let method = private_function(scope, css_host, "readAdopted")?;
    let adopted = method
        .call(scope, css_host.into(), &[document.into()])
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .ok_or("DOM raster adopted stylesheet capture unavailable")?;
    if adopted.length() != 0 {
        return Err("DOM raster unsupported adopted stylesheet".into());
    }
    Ok(())
}

fn validate_document_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> Result<(), String> {
    if !host::is_browsing_context() {
        return Err("DOM raster requires a live browsing-context HTML Document".into());
    }
    reject_adopted_sheets(scope, document)?;
    let presentation = host::sample_presented_effects(scope, document, &[])
        .ok_or("DOM raster cannot certify static presentation state")?;
    if presentation
        .targets
        .iter()
        .any(|target| !static_target(target))
    {
        return Err("DOM raster unsupported animation presentation state".into());
    }
    Ok(())
}

fn static_target(target: &host::PresentedTarget) -> bool {
    if target.establishes_stacking_context || !target.css_animation_names.is_empty() {
        return false;
    }
    empty_presentation(&target.presentation) && target.effects.iter().all(canceled_effect)
}

fn empty_presentation(state: &host::PresentedTargetState) -> bool {
    match state {
        host::PresentedTargetState::Certified {
            animation,
            transition,
        } => animation.is_empty() && transition.is_empty(),
        host::PresentedTargetState::Unknown { .. } => false,
    }
}

fn canceled_effect(effect: &host::CssEffectLifecycle) -> bool {
    effect.phase == host::CssEffectPhase::Idle
        && effect.play_state == "idle"
        && !effect.pending
        && !effect.contributes
}

fn freeze_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<String, String> {
    let css = v8::Local::<v8::String>::try_from(args.get(1))
        .map_err(|_| "DOM raster requires explicit CSS")?
        .to_rust_string_lossy(scope);
    let width = dimension(scope, args.get(2))?;
    let height = dimension(scope, args.get(3))?;
    check_size("", &css, width, height)?;
    validate_css(&css)?;
    freeze(scope, args.get(0))
}

pub(crate) fn native_freeze<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue,
) {
    match freeze_args(scope, &args) {
        Ok(html) => {
            let text = v8::String::new(scope, &html).unwrap();
            rv.set(text.into());
        }
        Err(error) => crate::node_compat::throw_error(scope, &error),
    }
}

fn paint(html: &str, css: &str, width: u32, height: u32) -> Result<Vec<u8>, String> {
    check_size(html, css, width, height)?;
    validate_css(css)?;
    let tree = Tree::parse(html);
    validate_capture_tree(&tree, tree.root())?;
    turbo_dom_raster::screenshot_png_with_css(
        html,
        css,
        turbo_dom_raster::Viewport { width, height },
    )
}

fn paint_args(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
) -> Result<Vec<u8>, String> {
    let html = v8::Local::<v8::String>::try_from(args.get(0))
        .map_err(|_| "DOM raster requires frozen HTML")?
        .to_rust_string_lossy(scope);
    let css = v8::Local::<v8::String>::try_from(args.get(1))
        .map_err(|_| "DOM raster requires explicit CSS")?
        .to_rust_string_lossy(scope);
    let width = dimension(scope, args.get(2))?;
    let height = dimension(scope, args.get(3))?;
    paint(&html, &css, width, height)
}

fn dimension(scope: &mut v8::PinScope, value: v8::Local<v8::Value>) -> Result<u32, String> {
    let value = value
        .number_value(scope)
        .ok_or("DOM raster invalid viewport")?;
    if !value.is_finite() || value.fract() != 0.0 || !(1.0..=4096.0).contains(&value) {
        return Err("DOM raster invalid viewport".into());
    }
    Ok(value as u32)
}

pub(crate) fn native_paint(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    match paint_args(scope, &args) {
        Ok(bytes) => crate::node_compat::return_bytes(scope, &mut rv, bytes),
        Err(error) => crate::node_compat::throw_error(scope, &error),
    }
}

#[cfg(test)]
#[path = "dom_raster_tests.rs"]
mod tests;
