#!/usr/bin/env bash
# Renders the specimen app headlessly, one full-size PNG per frame (2560x1600 at the default
# 1280x800 window and 2x scale). Nothing here opens a window.
#
#   scripts/render.sh OUT                         every direction: inbox in light, runs in dark
#   scripts/render.sh OUT VIEW MODE [SCENE]       every direction in one view and appearance
#   scripts/render.sh OUT VIEW MODE SCENE THEME   one direction
#
# VIEW   inbox | drafts | sent | archive | runs | settings
# MODE   light | dark
# SCENE  view (default) | list | reply | picked | search-empty | palette | directions |
#        compose | stop-run | running | diverged | shortcuts | toast
# THEME  a direction id, as printed by `rune-ui-showcase --directions`
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bin="$root/target/debug/rune-ui-showcase"
cargo build --quiet --manifest-path "$root/Cargo.toml" -p rune-ui-showcase

out=${1:?usage: scripts/render.sh OUT [VIEW MODE [SCENE [THEME]]]}
mkdir -p "$out"
out=$(cd "$out" && pwd)

one() { # view mode scene theme
  local dark=0; [ "$2" = dark ] && dark=1
  RUNE_THEME=$4 RUNE_DARK=$dark RUNE_VIEW=$1 "$bin" --snap "$out/$4-$2-$1-$3.png" --scene "$3" --settle >/dev/null 2>&1
}

# Every direction from one process: the app starts on the first direction and Ctrl+Alt+] steps
# to the next whatever is open, so a script of key presses a second apart and one frame a
# second is the whole catalogue.
sweep() { # view mode scene
  local dark=0; [ "$2" = dark ] && dark=1
  mapfile -t themes < <("$bin" --directions)
  local n=${#themes[@]} tmp
  tmp=$(mktemp -d)
  {
    printf '['
    for ((k = 1; k < n; k++)); do
      printf '{"t": %d.0, "type": "key", "name": "]", "cmd": true, "alt": true}' "$((k + 1))"
      [ "$k" -lt $((n - 1)) ] && printf ','
    done
    printf ']'
  } >"$tmp/steps.json"
  RUNE_THEME=${themes[0]} RUNE_DARK=$dark RUNE_VIEW=$1 "$bin" --scene "$3" \
    --script "$tmp/steps.json" --start 0.8 --fps 1 --frames "$n" --out "$tmp" >/dev/null 2>&1
  local i=0
  for frame in "$tmp"/frame_*.png; do
    mv "$frame" "$out/${themes[$i]}-$2-$1-$3.png"
    i=$((i + 1))
  done
  rm -rf "$tmp"
  echo "$i frames: $1, $2, $3"
}

case $# in
  1) sweep inbox light view; sweep runs dark view ;;
  3 | 4) sweep "$2" "$3" "${4:-view}" ;;
  5) one "$2" "$3" "$4" "$5"; echo "$out/$5-$3-$2-$4.png" ;;
  *) echo "usage: scripts/render.sh OUT [VIEW MODE [SCENE [THEME]]]" >&2; exit 2 ;;
esac
