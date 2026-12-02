#!/bin/sh
# Type-checks src/display/rich_clipboard_ios.rs (copying formatted text to
# iOS's pasteboard) for iOS without the whole app, whose C dependencies
# (aws-lc-sys and others) need Xcode's toolchain. The module needs only
# objc2 and objc2-foundation, at the versions Cargo.lock pins.
# Needs: rustup target add aarch64-apple-ios
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/src"
# The 0.6 and 0.3 lines, which the app (and gpui-mobile) uses; older ones are
# also locked for others.
objc2=$(awk '/^name = "objc2"$/ { getline; gsub(/"/, "", $3); if ($3 ~ /^0\.6\./) v = $3 } END { print v }' "$root/Cargo.lock")
foundation=$(awk '/^name = "objc2-foundation"$/ { getline; gsub(/"/, "", $3); if ($3 ~ /^0\.3\./) v = $3 } END { print v }' "$root/Cargo.lock")
cat >"$dir/Cargo.toml" <<TOML
[package]
name = "ios-rich-clipboard-check"
version = "0.0.0"
edition = "2024"

[dependencies]
objc2 = "=$objc2"
objc2-foundation = { version = "=$foundation", default-features = false, features = ["std", "NSArray", "NSData", "NSDate", "NSDictionary", "NSError", "NSObject", "NSPropertyList", "NSString", "NSValue"] }
TOML
cat >"$dir/src/lib.rs" <<RS
#[path = "$root/src/display/rich_clipboard_ios.rs"]
mod ios;
pub fn write_html(html: &str, text: &str) -> bool {
    ios::write_html(html, text)
}
RS
cp "$root/Cargo.lock" "$dir/"
cd "$dir"
cargo clippy --offline --target aarch64-apple-ios -- -D warnings
