#!/bin/sh
# Type-checks the macOS Share extension's Rust side (src/manage/shares.rs and
# src/manage/group_container.rs) for macOS without the whole app, whose C
# dependencies (aws-lc-sys and others) need Xcode's toolchain. The modules
# need only objc2-foundation, url, uuid, serde, serde_json and libc, at the
# versions Cargo.lock pins, and Picacho's cache folder (`paths`), stubbed here.
# The modules' tests run with `cargo test` on any system.
# Needs: rustup target add aarch64-apple-darwin
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/src"
# A locked version of `name` on the line starting with `line` (0.6., 0.3.…).
locked() {
    awk -v name="$1" -v line="$2" '$0 == "name = \"" name "\"" { getline; gsub(/"/, "", $3); if (index($3, line) == 1) v = $3 } END { print v }' "$root/Cargo.lock"
}
cat >"$dir/Cargo.toml" <<EOF
[package]
name = "shares-check"
version = "0.0.0"
edition = "2024"

[dependencies]
libc = "=$(locked libc 0.2.)"
serde = { version = "=$(locked serde 1.)", features = ["derive"] }
serde_json = "=$(locked serde_json 1.)"
url = "=$(locked url 2.)"
uuid = { version = "=$(locked uuid 1.)", features = ["v4"] }
objc2 = "=$(locked objc2 0.6.)"
objc2-foundation = { version = "=$(locked objc2-foundation 0.3.)", default-features = false, features = ["std", "NSArray", "NSBundle", "NSFileManager", "NSString", "NSURL", "NSObject"] }
EOF
cat >"$dir/src/lib.rs" <<EOF
#![deny(warnings)]
pub mod manage {
    pub mod paths {
        pub fn cache_dir_for(data: &std::path::Path) -> std::path::PathBuf {
            data.to_owned()
        }
    }
    #[path = "$root/src/manage/group_container.rs"]
    pub mod group_container;
    #[path = "$root/src/manage/shares.rs"]
    pub mod shares;
}
pub fn use_all(data: &std::path::Path) -> bool {
    let shares = manage::shares::collect(data);
    manage::shares::waiting()
        && manage::shares::is_link(manage::shares::LINK)
        && manage::shares::holds(data, data)
        && shares.iter().all(|s| !s.subject.is_empty() || !s.text.is_empty() || !s.files.is_empty())
}
EOF
cp "$root/Cargo.lock" "$dir/Cargo.lock"
echo "Checking shares.rs and group_container.rs for aarch64-apple-darwin"
cargo check --quiet --manifest-path "$dir/Cargo.toml" --target aarch64-apple-darwin --target-dir "$root/target/shares-check"
