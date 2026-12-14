#!/bin/sh
# Builds Picacho for iPhone and iPad, and installs it on a connected device.
#
#   sh scripts/bundle-ios.sh [--debug] [--no-install] [--simulator]
#
# --simulator builds for the iOS Simulator (`rustup target add
# aarch64-apple-ios-sim`) and runs it there instead, booting
# PICACHO_IOS_SIMULATOR (default: the first available iPhone) if needed.
#
# Needs Xcode signed in to an Apple account (Settings > Accounts), XcodeGen
# (`brew install xcodegen`) and `rustup target add aarch64-apple-ios`. The
# device must be connected or paired, with Developer Mode on.
#
# Optional settings:
#   PICACHO_IOS_TEAM       signing team ID (default: the first team in Xcode)
#   PICACHO_IOS_BUNDLE_ID  bundle identifier (default: tech.pinal.picacho);
#                          a free Apple account may need one of its own
#   PICACHO_IOS_DEVICE     device name or UDID (default: the first iPhone or
#                          iPad that is connected)
#   PICACHO_IOS_MAIL_CLIENT  1 (default) signs Picacho with the mail client
#                          entitlement, so it can be the default mail app;
#                          0 for a team Apple hasn't granted it to (a free
#                          account): `mailto:` links and email files still
#                          open in Picacho when chosen, but iOS won't offer
#                          it as the default
#   PICACHO_IOS_PUSH       1 (default) signs Picacho for APNs (instant
#                          notifications, through the push relay); 0 for a
#                          team without the Push Notifications capability
#                          (a free account): mail is still checked by
#                          background app refresh
#   PICACHO_IOS_PUSH_FILTERING  1 (default) signs the Notification Service
#                          Extension with Apple's filtering entitlement, so
#                          a push that brought nothing new shows nothing; 0
#                          for a team Apple hasn't granted it to: such a
#                          push shows quietly in Notification Center
#   PICACHO_IOS_ICLOUD     1 (default) signs Picacho with its iCloud
#                          container (iCloud.<bundle ID>), for sharing large
#                          attachments from iCloud Drive; 0 for a team
#                          without the iCloud capability (a free account):
#                          iCloud Drive then isn't usable
#   PICACHO_IOS_CONTACT_NOTES  1 (default) signs Picacho with Apple's contact
#                          notes entitlement, so copies in Contacts carry
#                          each contact's note both ways; 0 for a team
#                          Apple hasn't granted it to: notes stay in Picacho
#   PICACHO_IOS_SMARTCARD  0 (default) signs without the smart card
#                          entitlement (com.apple.security.smartcard), which
#                          Apple grants on request: security keys work held
#                          to an iPhone (NFC) but not plugged into USB-C,
#                          where CryptoTokenKit's slot manager is nil without
#                          it; 1 for a team Apple has granted it to
set -eu
cd "$(dirname "$0")/.."

profile=release
install=1
simulator=0
for arg in "$@"; do
    case "$arg" in
        --debug) profile=debug ;;
        --no-install) install=0 ;;
        --simulator) simulator=1 ;;
        *) echo "usage: $0 [--debug] [--no-install] [--simulator]" >&2; exit 2 ;;
    esac
done

# Sign-in registrations are compiled in, as in scripts/bundle.sh.
if [ -f .env ]; then
    set -a
    . ./.env
    set +a
fi

mail_client="${PICACHO_IOS_MAIL_CLIENT:-1}"
push="${PICACHO_IOS_PUSH:-1}"
push_filtering="${PICACHO_IOS_PUSH_FILTERING:-1}"
icloud="${PICACHO_IOS_ICLOUD:-1}"
contact_notes="${PICACHO_IOS_CONTACT_NOTES:-1}"
smartcard="${PICACHO_IOS_SMARTCARD:-0}"
for setting in "PICACHO_IOS_MAIL_CLIENT=$mail_client" "PICACHO_IOS_PUSH=$push" \
    "PICACHO_IOS_PUSH_FILTERING=$push_filtering" "PICACHO_IOS_ICLOUD=$icloud" \
    "PICACHO_IOS_CONTACT_NOTES=$contact_notes" "PICACHO_IOS_SMARTCARD=$smartcard"; do
    case "${setting#*=}" in
        0|1) ;;
        *) echo "${setting%%=*} must be 0 or 1." >&2; exit 2 ;;
    esac
done
if [ "$push" = 0 ]; then
    push_filtering=0
fi

export IPHONEOS_DEPLOYMENT_TARGET=17.0
if [ "$simulator" = 1 ]; then
    target=aarch64-apple-ios-sim
    sdk=iphonesimulator
    destination="generic/platform=iOS Simulator"
else
    target=aarch64-apple-ios
    sdk=iphoneos
    destination=generic/platform=iOS
fi
if [ "$profile" = release ]; then
    cargo rustc --lib --release --locked --target "$target" --crate-type staticlib
    configuration=Release
else
    cargo rustc --lib --locked --target "$target" --crate-type staticlib
    configuration=Debug
fi

team="${PICACHO_IOS_TEAM:-$(defaults read com.apple.dt.Xcode IDEProvisioningTeamByIdentifier 2>/dev/null \
    | sed -n 's/.*teamID = \([A-Z0-9]*\);.*/\1/p' | head -n 1)}"
if [ -z "$team" ]; then
    echo "No signing team: sign in to Xcode (Settings > Accounts) or set PICACHO_IOS_TEAM." >&2
    exit 1
fi
bundle_id="${PICACHO_IOS_BUNDLE_ID:-tech.pinal.picacho}"

(cd packaging/ios && xcodegen generate --quiet)
# XcodeGen writes the entitlements files each time it generates the
# project; a build without a managed entitlement signs without it, and the
# files are put back however the build ends.
app_entitlements=packaging/ios/Picacho.entitlements
nse_entitlements=packaging/ios/NotificationService/PicachoNotificationService.entitlements
if [ "$mail_client" = 0 ] || [ "$push" = 0 ] || [ "$push_filtering" = 0 ] || [ "$icloud" = 0 ] \
    || [ "$contact_notes" = 0 ] || [ "$smartcard" = 0 ]; then
    mkdir -p target/ios-build
    cp "$app_entitlements" target/ios-build/Picacho.entitlements.kept
    cp "$nse_entitlements" target/ios-build/PicachoNotificationService.entitlements.kept
    trap 'mv -f target/ios-build/Picacho.entitlements.kept packaging/ios/Picacho.entitlements;
          mv -f target/ios-build/PicachoNotificationService.entitlements.kept packaging/ios/NotificationService/PicachoNotificationService.entitlements' EXIT
fi
if [ "$mail_client" = 0 ]; then
    plutil -remove com.apple.developer.mail-client "$app_entitlements"
fi
if [ "$push" = 0 ]; then
    plutil -remove aps-environment "$app_entitlements"
fi
if [ "$smartcard" = 0 ]; then
    plutil -remove com.apple.security.smartcard "$app_entitlements"
fi
if [ "$icloud" = 0 ]; then
    # PlistBuddy: its key paths are separated by colons, not the keys' dots.
    for key in com.apple.developer.icloud-container-identifiers \
        com.apple.developer.ubiquity-container-identifiers com.apple.developer.icloud-services; do
        /usr/libexec/PlistBuddy -c "Delete :$key" "$app_entitlements"
    done
fi
notes=YES
if [ "$contact_notes" = 0 ]; then
    plutil -remove com.apple.developer.contacts.notes "$app_entitlements"
    notes=NO
fi
filtering=YES
if [ "$push_filtering" = 0 ]; then
    plutil -remove com.apple.developer.usernotifications.filtering "$nse_entitlements"
    filtering=NO
fi
if ! xcodebuild \
    -project packaging/ios/Picacho.xcodeproj \
    -scheme Picacho \
    -configuration "$configuration" \
    -destination "$destination" \
    -derivedDataPath target/ios-build \
    -allowProvisioningUpdates \
    -quiet \
    DEVELOPMENT_TEAM="$team" \
    PICACHO_BUNDLE_ID="$bundle_id" \
    PICACHO_PUSH_FILTERING="$filtering" \
    PICACHO_CONTACT_NOTES="$notes" \
    RUST_PROFILE="$profile" \
    build; then
    if [ "$mail_client" = 1 ]; then
        echo "If signing failed for com.apple.developer.mail-client, your team hasn't been" >&2
        echo "granted the mail client entitlement: build with PICACHO_IOS_MAIL_CLIENT=0." >&2
    fi
    if [ "$push_filtering" = 1 ]; then
        echo "If signing failed for com.apple.developer.usernotifications.filtering, your team" >&2
        echo "hasn't been granted it: build with PICACHO_IOS_PUSH_FILTERING=0." >&2
    fi
    if [ "$push" = 1 ]; then
        echo "If signing failed for aps-environment (Push Notifications), build with" >&2
        echo "PICACHO_IOS_PUSH=0." >&2
    fi
    if [ "$contact_notes" = 1 ]; then
        echo "If signing failed for com.apple.developer.contacts.notes, your team hasn't been" >&2
        echo "granted it: build with PICACHO_IOS_CONTACT_NOTES=0." >&2
    fi
    if [ "$smartcard" = 1 ]; then
        echo "If signing failed for com.apple.security.smartcard, your team hasn't been" >&2
        echo "granted it: build with PICACHO_IOS_SMARTCARD=0 (keys then work over NFC only)." >&2
    fi
    if [ "$icloud" = 1 ]; then
        echo "If signing failed for the iCloud container (iCloud.$bundle_id), build with" >&2
        echo "PICACHO_IOS_ICLOUD=0." >&2
    fi
    exit 1
fi
app="target/ios-build/Build/Products/$configuration-$sdk/Picacho.app"
echo "Built $app"
[ "$install" = 1 ] || exit 0

if [ "$simulator" = 1 ]; then
    sim="${PICACHO_IOS_SIMULATOR:-$(xcrun simctl list devices available | sed -n 's/^ *\(iPhone[^(]*\) (\([0-9A-F-]*\)).*/\2/p' | head -n 1)}"
    if [ -z "$sim" ]; then
        echo "No iPhone simulator; install one in Xcode > Settings > Components." >&2
        exit 1
    fi
    xcrun simctl boot "$sim" 2>/dev/null || true
    open "$(xcode-select -p)/Applications/Simulator.app" || true
    xcrun simctl install "$sim" "$app"
    xcrun simctl launch --terminate-running-process "$sim" "$bundle_id"
    exit 0
fi

device="${PICACHO_IOS_DEVICE:-}"
if [ -z "$device" ]; then
    devices="$(mktemp)"
    xcrun devicectl list devices --json-output "$devices" >/dev/null
    device="$(python3 -I - "$devices" <<'EOF'
import json, sys
for d in json.load(open(sys.argv[1]))["result"]["devices"]:
    hardware = d.get("hardwareProperties", {})
    if hardware.get("deviceType") in ("iPhone", "iPad") and d.get("connectionProperties", {}).get("tunnelState") != "unavailable":
        print(hardware.get("udid") or d["identifier"])
        break
EOF
)"
    rm -f "$devices"
fi
if [ -z "$device" ]; then
    echo "No iPhone or iPad connected; connect one or set PICACHO_IOS_DEVICE." >&2
    exit 1
fi
xcrun devicectl device install app --device "$device" "$app"
xcrun devicectl device process launch --device "$device" --terminate-existing "$bundle_id"
