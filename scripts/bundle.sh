#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
profile="${1:-release}"
# Optional built-in sign-in registrations (see README, "Connect email"):
# PICACHO_GOOGLE_CLIENT_ID, PICACHO_GOOGLE_CLIENT_SECRET,
# PICACHO_MICROSOFT_CLIENT_ID, PICACHO_FASTMAIL_CLIENT_ID, PICACHO_PINAL_ACCOUNTS,
# PICACHO_PINAL_CLIENT_ID, PICACHO_PINAL_MAIL_DOMAINS, PICACHO_PINAL_IMAP,
# PICACHO_PINAL_SMTP.
# They are compiled in, so load them from .env (if present) before building.
if [ -f .env ]; then
    set -a
    . ./.env
    set +a
fi
if [ "$profile" = release ]; then
    cargo build --release --locked
else
    cargo build --locked
fi
if [ "$(uname -s)" != Darwin ]; then
    # Linux (and other Unix): no app bundle or code signing, just the binary.
    mkdir -p dist
    cp "target/$profile/picacho" dist/picacho
    echo "Built dist/picacho"
    exit 0
fi
bundle="dist/Picacho.app"
rm -rf "$bundle/Contents/Helpers" "$bundle/Contents/PlugIns" "$bundle/Contents/Frameworks"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "target/$profile/picacho" "$bundle/Contents/MacOS/picacho"
cp packaging/Info.plist "$bundle/Contents/Info.plist"
# The command line: Contents/Resources/bin/picacho finds the app through
# any symbolic link to it on PATH, which install-cli.sh makes (or a
# Homebrew cask's `binary`). Resources, sealed by the bundle's signature.
rm -rf "$bundle/Contents/Resources/bin"
mkdir -p "$bundle/Contents/Resources/bin"
install -m 755 packaging/macos/picacho-cli "$bundle/Contents/Resources/bin/picacho"
install -m 755 packaging/macos/install-cli.sh "$bundle/Contents/Resources/install-cli.sh"
if [ -f assets/AppIcon.icns ]; then
    cp assets/AppIcon.icns "$bundle/Contents/Resources/AppIcon.icns"
fi
# Info.plist's words by language (the Bluetooth prompt, the .eml file type).
for lproj in packaging/macos/*.lproj; do
    rm -rf "$bundle/Contents/Resources/$(basename "$lproj")"
    cp -R "$lproj" "$bundle/Contents/Resources/"
done
# Apple's Translation framework, for translating mail on the device (macOS 26
# and later): a small Swift library Picacho loads when it's there
# (src/manage/translate/system.rs). Without swiftc (Xcode or its command line
# tools), Picacho translates with its own models or a configured service.
translation=no
if command -v swiftc >/dev/null 2>&1; then
    mkdir -p "$bundle/Contents/Frameworks"
    if swiftc -O -emit-library -module-name PicachoTranslation \
        -target "$(uname -m)-apple-macos12.0" \
        -Xlinker -weak_framework -Xlinker Translation \
        packaging/apple/translation.swift \
        -o "$bundle/Contents/Frameworks/libpicacho_translation.dylib"; then
        translation=yes
    else
        echo "Leaving out Apple's translation: libpicacho_translation.dylib didn't build."
    fi
fi
# Apple's Foundation Models, for summarizing mail on the device (macOS 26 and
# later, with Apple Intelligence on): loaded the same way
# (src/manage/summarize/system.rs). It needs Xcode 26's SDK; without it,
# Picacho summarizes with its own model (Qwen3).
summarize=no
if command -v swiftc >/dev/null 2>&1; then
    mkdir -p "$bundle/Contents/Frameworks"
    if swiftc -O -emit-library -module-name PicachoSummarize \
        -target "$(uname -m)-apple-macos12.0" \
        -Xlinker -weak_framework -Xlinker FoundationModels \
        packaging/apple/summarize.swift \
        -o "$bundle/Contents/Frameworks/libpicacho_summarize.dylib"; then
        summarize=yes
    else
        echo "Leaving out Apple's summaries: libpicacho_summarize.dylib didn't build."
    fi
fi
# AVSpeechSynthesizer, for reading messages and digests aloud: loaded the same
# way (src/manage/speech/engine/apple.rs). Without it, Read Aloud says it
# isn't available on this Mac.
speech=no
if command -v swiftc >/dev/null 2>&1; then
    mkdir -p "$bundle/Contents/Frameworks"
    if swiftc -O -emit-library -module-name PicachoSpeech \
        -target "$(uname -m)-apple-macos12.0" \
        -framework AVFoundation \
        packaging/apple/speech.swift \
        -o "$bundle/Contents/Frameworks/libpicacho_speech.dylib"; then
        speech=yes
    else
        echo "Leaving out reading aloud: libpicacho_speech.dylib didn't build."
    fi
fi
# Ad-hoc signatures change identity on rebuild and can invalidate Keychain ACLs.
# A stable Apple Development/Developer ID identity preserves access across builds.
identity="${PICACHO_CODESIGN_IDENTITY:--}"
# The macOS extensions (packaging/macos/project.yml): Notification Center &
# Desktop widgets (WidgetKit), which read the snapshot Picacho writes, and the
# Share menu's Picacho, which leaves what was shared for it
# (src/manage/shares.rs). Both use an App Group container, which macOS grants
# only to apps signed by a team: the group is "<TEAM ID>.tech.pinal.picacho"
# (a team-prefixed group needs no provisioning profile, unlike "group.…").
# So they are built only with a signing identity (the team ID is taken from
# its name, "… (TEAMID)", or PICACHO_TEAM_ID), and with Xcode and XcodeGen.
team="${PICACHO_TEAM_ID:-}"
if [ -z "$team" ] && [ "$identity" != - ]; then
    team=$(printf '%s\n' "$identity" | sed -n 's/.*(\([A-Z0-9]\{10\}\)).*/\1/p')
fi
entitlements=""
widgets=no
share=no
extensions=target/macos-extensions
if [ -n "$team" ] && [ "$identity" != - ] \
    && command -v xcodegen >/dev/null 2>&1 && command -v xcodebuild >/dev/null 2>&1; then
    group="$team.tech.pinal.picacho"
    mkdir -p "$extensions"
    (cd packaging/macos && xcodegen generate --quiet)
    extension_cfg=Release
    [ "$profile" = release ] || extension_cfg=Debug
    # Builds one extension's scheme, unsigned (signed below, with the
    # entitlements naming the group).
    build_extension() {
        xcodebuild -project packaging/macos/PicachoMacExtensions.xcodeproj \
            -scheme "$1" \
            -configuration "$extension_cfg" \
            -derivedDataPath "$extensions" \
            PICACHO_APP_GROUP="$group" \
            CODE_SIGNING_ALLOWED=NO \
            -quiet \
            build
    }
    if build_extension PicachoWidgets; then
        mkdir -p "$bundle/Contents/PlugIns" "$bundle/Contents/Frameworks"
        cp -R "$extensions/Build/Products/$extension_cfg/PicachoWidgets.appex" \
            "$bundle/Contents/PlugIns/PicachoWidgets.appex"
        # Loaded by Picacho itself (src/manage/widgets.rs) to reload the
        # widgets' timelines: WidgetKit reloads the calling app's widgets, so
        # it must run in Picacho's process, not a helper's.
        swiftc -O -emit-library -module-name PicachoWidgetReload \
            packaging/macos/reload-widgets.swift \
            -o "$bundle/Contents/Frameworks/libpicacho_widget_reload.dylib"
        sed "s/\$(PICACHO_APP_GROUP)/$group/" packaging/macos/PicachoWidgets.entitlements \
            > "$extensions/PicachoWidgets.entitlements"
        widgets=yes
    else
        echo "Leaving out the macOS widgets: PicachoWidgets.appex didn't build."
    fi
    if build_extension PicachoShare; then
        mkdir -p "$bundle/Contents/PlugIns"
        cp -R "$extensions/Build/Products/$extension_cfg/PicachoShare.appex" \
            "$bundle/Contents/PlugIns/PicachoShare.appex"
        sed "s/\$(PICACHO_APP_GROUP)/$group/" packaging/macos/PicachoShare.entitlements \
            > "$extensions/PicachoShare.entitlements"
        share=yes
    else
        echo "Leaving out the Share menu's Picacho: PicachoShare.appex didn't build."
    fi
    if [ "$widgets" = yes ] || [ "$share" = yes ]; then
        # Where Picacho finds the group: the widgets' snapshot, and the shares.
        /usr/libexec/PlistBuddy -c "Add :PicachoAppGroup string $group" "$bundle/Contents/Info.plist"
        sed "s/\$(PICACHO_APP_GROUP)/$group/" packaging/macos/Picacho.entitlements \
            > "$extensions/Picacho.entitlements"
        entitlements="$extensions/Picacho.entitlements"
    fi
else
    echo "Leaving out the macOS widgets and Share menu: they need PICACHO_CODESIGN_IDENTITY"
    echo "(a team's signing identity, or PICACHO_TEAM_ID), Xcode and XcodeGen."
fi
# iCloud Drive for large attachments (src/manage/cloud/icloud.rs): Picacho's
# own iCloud container, which iCloud Drive shows as "Picacho" and whose files
# iCloud makes links to. Its entitlements are restricted: macOS runs an app
# signed with them only with a provisioning profile that grants them, so
# they are added only with one (PICACHO_MACOS_PROVISIONING_PROFILE, a
# Developer ID or Apple Development profile for tech.pinal.picacho with the
# iCloud capability and the container PICACHO_ICLOUD_CONTAINER, default
# iCloud.tech.pinal.picacho). Without it, Picacho uses the iCloud Drive
# folder itself.
icloud=no
provisioning="${PICACHO_MACOS_PROVISIONING_PROFILE:-}"
container="${PICACHO_ICLOUD_CONTAINER:-iCloud.tech.pinal.picacho}"
pb() { /usr/libexec/PlistBuddy "$@"; }
if [ -n "$provisioning" ]; then
    if [ -z "$team" ] || [ "$identity" = - ]; then
        echo "PICACHO_MACOS_PROVISIONING_PROFILE needs PICACHO_CODESIGN_IDENTITY, a signing" >&2
        echo "identity of the profile's team." >&2
        exit 1
    fi
    case "$container" in
        iCloud.*) ;;
        *) echo "PICACHO_ICLOUD_CONTAINER must start with iCloud." >&2; exit 1 ;;
    esac
    mkdir -p "$extensions"
    profile_plist="$extensions/provisioning.plist"
    security cms -D -i "$provisioning" > "$profile_plist"
    containers=$(pb -c "Print :Entitlements:com.apple.developer.ubiquity-container-identifiers" \
        "$profile_plist" 2>/dev/null || true)
    if ! printf '%s\n' "$containers" | grep -q -x -F -e "    $container" -e '    *'; then
        echo "The provisioning profile doesn't grant the iCloud container $container." >&2
        exit 1
    fi
    profile_team=$(pb -c "Print :Entitlements:com.apple.developer.team-identifier" "$profile_plist" 2>/dev/null || true)
    if [ "$profile_team" != "$team" ]; then
        echo "The provisioning profile is team $profile_team's, not $team's." >&2
        exit 1
    fi
    cp "$provisioning" "$bundle/Contents/embedded.provisionprofile"
    info="$bundle/Contents/Info.plist"
    pb -c "Add :PicachoICloudContainer string $container" \
        -c "Add :NSUbiquitousContainers dict" \
        -c "Add :NSUbiquitousContainers:$container dict" \
        -c "Add :NSUbiquitousContainers:$container:NSUbiquitousContainerIsDocumentScopePublic bool true" \
        -c "Add :NSUbiquitousContainers:$container:NSUbiquitousContainerName string Picacho" \
        -c "Add :NSUbiquitousContainers:$container:NSUbiquitousContainerSupportedFolderLevels string Any" \
        "$info"
    if [ -z "$entitlements" ]; then
        cp packaging/macos/Picacho.entitlements "$extensions/Picacho.entitlements"
        pb -c "Delete :com.apple.security.application-groups" "$extensions/Picacho.entitlements"
        entitlements="$extensions/Picacho.entitlements"
    fi
    pb -c "Add :com.apple.application-identifier string $team.tech.pinal.picacho" \
        -c "Add :com.apple.developer.team-identifier string $team" \
        -c "Add :com.apple.developer.icloud-container-identifiers array" \
        -c "Add :com.apple.developer.icloud-container-identifiers:0 string $container" \
        -c "Add :com.apple.developer.ubiquity-container-identifiers array" \
        -c "Add :com.apple.developer.ubiquity-container-identifiers:0 string $container" \
        -c "Add :com.apple.developer.icloud-services array" \
        -c "Add :com.apple.developer.icloud-services:0 string CloudDocuments" \
        "$entitlements"
    # The container environment the profile grants (Developer ID profiles
    # name Production).
    environments=$(pb -c "Print :Entitlements:com.apple.developer.icloud-container-environment" \
        "$profile_plist" 2>/dev/null || true)
    for environment in Production Development; do
        if printf '%s\n' "$environments" | grep -q -w "$environment"; then
            pb -c "Add :com.apple.developer.icloud-container-environment string $environment" "$entitlements"
            break
        fi
    done
    icloud=yes
else
    echo "Using the iCloud Drive folder for large attachments; set"
    echo "PICACHO_MACOS_PROVISIONING_PROFILE for Picacho's own iCloud container."
fi
if [ "$translation" = yes ]; then
    if [ "$identity" = - ]; then
        codesign --force --sign - "$bundle/Contents/Frameworks/libpicacho_translation.dylib"
    else
        codesign --force --options runtime --timestamp --sign "$identity" \
            "$bundle/Contents/Frameworks/libpicacho_translation.dylib"
    fi
fi
if [ "$summarize" = yes ]; then
    if [ "$identity" = - ]; then
        codesign --force --sign - "$bundle/Contents/Frameworks/libpicacho_summarize.dylib"
    else
        codesign --force --options runtime --timestamp --sign "$identity" \
            "$bundle/Contents/Frameworks/libpicacho_summarize.dylib"
    fi
fi
if [ "$speech" = yes ]; then
    if [ "$identity" = - ]; then
        codesign --force --sign - "$bundle/Contents/Frameworks/libpicacho_speech.dylib"
    else
        codesign --force --options runtime --timestamp --sign "$identity" \
            "$bundle/Contents/Frameworks/libpicacho_speech.dylib"
    fi
fi
if [ "$identity" = - ]; then
    echo "Using ad-hoc signing; macOS may request Keychain access again after rebuilds."
    echo "Set PICACHO_CODESIGN_IDENTITY to a stable signing identity to preserve access."
    codesign --force --sign - "$bundle"
else
    if [ "$widgets" = yes ]; then
        codesign --force --options runtime --timestamp --sign "$identity" \
            "$bundle/Contents/Frameworks/libpicacho_widget_reload.dylib"
        codesign --force --options runtime --timestamp \
            --entitlements "$extensions/PicachoWidgets.entitlements" \
            --sign "$identity" "$bundle/Contents/PlugIns/PicachoWidgets.appex"
    fi
    if [ "$share" = yes ]; then
        codesign --force --options runtime --timestamp \
            --entitlements "$extensions/PicachoShare.entitlements" \
            --sign "$identity" "$bundle/Contents/PlugIns/PicachoShare.appex"
    fi
    if [ -n "$entitlements" ]; then
        codesign --force --options runtime --timestamp --entitlements "$entitlements" \
            --sign "$identity" "$bundle"
    else
        codesign --force --options runtime --timestamp --sign "$identity" "$bundle"
    fi
fi
codesign --verify --strict "$bundle"
echo "Built $bundle"
