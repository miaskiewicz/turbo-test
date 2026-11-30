//! The standalone binary embeds the same reviewed protocol helpers as the Node tests.
const VALUES: &str = include_str!("legacy_addon_values.cjs");
const REFLECTION: &str = include_str!("legacy_addon_reflection.cjs");
const OWNERS: &str = include_str!("legacy_addon_owners.cjs");

fn helpers() -> String {
    [VALUES, REFLECTION, OWNERS].join("\n")
}

pub(crate) fn worker_source() -> String {
    format!("{}\n{}", helpers(), include_str!("legacy_addon_worker.cjs"))
}

pub(crate) fn guest_source() -> String {
    format!(
        "{}\n{}\n{}",
        helpers(),
        include_str!("node_legacy_addon_async.js"),
        include_str!("node_legacy_addon_bridge.js")
    )
}
