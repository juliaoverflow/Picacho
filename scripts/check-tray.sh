#!/bin/sh
# Type-checks and lints src/display/tray.rs's macOS and Windows tray
# (tray-icon) without the whole app, whose C dependencies need Xcode's
# toolchain for macOS. The module needs only tray-icon, image and futures,
# at the versions Cargo.lock pins, and a few items of the widgets and the
# store, stubbed here.
# Needs: rustup target add aarch64-apple-darwin x86_64-pc-windows-gnu, and
# clang (tray-icon's Objective-C helper for macOS).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/src"
# The locked version of `name` (the first, should there be several).
locked() {
    awk -v name="$1" '$0 == "name = \"" name "\"" { getline; gsub(/"/, "", $3); print $3; exit }' "$root/Cargo.lock"
}
cat >"$dir/Cargo.toml" <<EOF
[package]
name = "tray-check"
version = "0.0.0"
edition = "2024"

[dependencies]
futures = "0.3"
image = { version = "=$(locked image)", default-features = false, features = ["png"] }
tray-icon = { version = "=$(locked tray-icon)", default-features = false }
EOF
cat >"$dir/src/lib.rs" <<EOF
#![deny(warnings)]
macro_rules! t {
    (\$id:literal) => { \$id };
    (\$id:literal, \$(\$n:ident = \$v:expr),+ \$(,)?) => {{ \$(let _ = &\$v;)+ format!("{}", \$id) }};
}
pub mod manage {
    pub mod store { pub struct Store { pub path: std::path::PathBuf } }
    pub mod widgets {
        pub struct WidgetWorkspace { pub id: String, pub name: String, pub on: bool }
        pub struct Snapshot { pub total_unread: usize, pub workspace: String, pub workspaces: Vec<WidgetWorkspace> }
        pub fn read_cached(_: &std::path::Path) -> Option<Snapshot> { None }
        pub fn subscribe() -> futures::channel::mpsc::UnboundedReceiver<Snapshot> {
            futures::channel::mpsc::unbounded().1
        }
    }
}
pub mod display {
    #[path = "$root/src/display/tray.rs"]
    pub(crate) mod tray;
    pub fn use_all(store: &crate::manage::store::Store) {
        let (commands, _requests) = futures::channel::mpsc::unbounded();
        let shown: Option<tray::Tray> = tray::create(commands);
        tray::follow(store);
        tray::relabel();
        tray::apply();
        let _ = [
            tray::TrayCommand::Open,
            tray::TrayCommand::Widget,
            tray::TrayCommand::Workspace(None),
            tray::TrayCommand::Refresh,
            tray::TrayCommand::Quit,
        ];
        drop(shown);
    }
}
EOF
cp "$root/Cargo.lock" "$dir/Cargo.lock"
for target in aarch64-apple-darwin x86_64-pc-windows-gnu; do
    echo "Checking tray.rs for $target"
    CC_aarch64_apple_darwin="${CC_aarch64_apple_darwin:-clang}" \
        cargo clippy --quiet --manifest-path "$dir/Cargo.toml" --target "$target" \
        --target-dir "$root/target/tray-check"
done
