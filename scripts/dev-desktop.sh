#!/usr/bin/env bash
# Runs a debug Picacho on a virtual desktop of its own (headless KWin), to
# drive and screenshot it without touching your session. Linux with KDE's
# kwin_wayland and spectacle.
#
#   scripts/dev-desktop.sh start [--sample] [--mobile] [--size WxH] [--no-build]
#   scripts/dev-desktop.sh do 'action sample' 'action dark' ...
#   scripts/dev-desktop.sh snap NAME          # writes $STATE/shots/NAME.png, prints its path
#   scripts/dev-desktop.sh stop
#
# `do` lines are src/display/devdriver.rs's commands. Each waits for the
# window to take it in (WAIT seconds, default 1.5). The profile lives in
# $STATE/home (fresh on each start); STATE defaults to /tmp/picacho-desktop-$USER.
set -euo pipefail

STATE=${PICACHO_DESKTOP_STATE:-/tmp/picacho-desktop-$USER}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SOCKET=picacho-desktop-$$

die() { echo "dev-desktop: $*" >&2; exit 1; }

session_env() {
  [ -f "$STATE/env" ] || die "not running (scripts/dev-desktop.sh start)"
  # shellcheck disable=SC1091
  source "$STATE/env"
}

stop() {
  local f
  # KWin leaves the session's process group, so it's stopped by its own id.
  for f in "$STATE/kwin.pid" "$STATE/pid"; do
    if [ -f "$f" ]; then
      kill -- "-$(cat "$f")" 2>/dev/null || kill "$(cat "$f")" 2>/dev/null || true
    fi
  done
  rm -f "$STATE/pid" "$STATE/kwin.pid" "$STATE/env"
}

case ${1:-} in
start)
  shift
  sample=0 mobile=0 build=1 size=1500x950
  while [ $# -gt 0 ]; do
    case $1 in
      --sample) sample=1 ;;
      --mobile) mobile=1 ;;
      --no-build) build=0 ;;
      --size) size=$2; shift ;;
      *) die "unknown option $1" ;;
    esac
    shift
  done
  command -v kwin_wayland >/dev/null || die "needs kwin_wayland"
  command -v spectacle >/dev/null || die "needs spectacle"
  stop
  if [ $build = 1 ]; then
    (cd "$ROOT" && cargo build --locked --features sample-data)
  fi
  rm -rf "$STATE/home" "$STATE/dev"
  mkdir -p "$STATE/home" "$STATE/dev" "$STATE/shots"
  # KDE_DEBUG keeps KWin's crash handler from popping up on your desktop.
  setsid dbus-run-session -- bash -c '
    echo "export DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS WAYLAND_DISPLAY='"$SOCKET"'" > "'"$STATE"'/env"
    KDE_DEBUG=1 kwin_wayland --virtual --no-lockscreen --socket '"$SOCKET"' \
      --width '"${size%x*}"' --height '"${size#*x}"' > "'"$STATE"'/kwin.log" 2>&1 &
    echo $! > "'"$STATE"'/kwin.pid"
    for _ in $(seq 50); do [ -S "$XDG_RUNTIME_DIR/'"$SOCKET"'" ] && break; sleep 0.2; done
    unset DISPLAY
    export WAYLAND_DISPLAY='"$SOCKET"' PICACHO_HOME="'"$STATE"'/home" PICACHO_DEV_DIR="'"$STATE"'/dev"
    '"$([ $mobile = 1 ] && echo 'export PICACHO_MOBILE=1')"'
    exec "'"$ROOT"'/target/debug/picacho" > "'"$STATE"'/picacho.log" 2>&1
  ' > /dev/null 2>&1 &
  echo $! > "$STATE/pid"
  # The first command waits for the window to be up.
  for _ in $(seq 120); do
    grep -q . "$STATE/picacho.log" 2>/dev/null && break
    sleep 0.5
  done
  sleep 4
  if [ $sample = 1 ]; then
    "$0" do 'action sample'
    sleep 3
  fi
  echo "running: logs in $STATE"
  ;;
do)
  shift
  session_env
  for line in "$@"; do echo "$line" >> "$STATE/dev/cmd"; done
  # The driver reads the file every 150 ms and waits 400 ms between lines.
  sleep "${WAIT:-$(awk "BEGIN { print 1 + 0.5 * $# }")}"
  ;;
snap)
  name=${2:?name}
  session_env
  rm -f "$STATE/shots/$name.png"
  spectacle --background --nonotify --fullscreen --output "$STATE/shots/$name.png" \
    > "$STATE/spectacle.log" 2>&1
  for _ in $(seq 40); do [ -s "$STATE/shots/$name.png" ] && break; sleep 0.25; done
  [ -s "$STATE/shots/$name.png" ] || die "no screenshot (see $STATE/spectacle.log)"
  echo "$STATE/shots/$name.png"
  ;;
stop)
  stop
  ;;
*)
  sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
  ;;
esac
