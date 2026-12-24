#!/usr/bin/env bash
# Renders the specimen app headlessly, one full-size PNG per frame (2560x1600 at the default
# 1280x800 window and 2x scale). Nothing here opens a window.
#
#   scripts/render.sh OUT                         every direction: inbox in light, runs in dark
#   scripts/render.sh OUT VIEW MODE [SCENE]       every direction in one view and appearance
#   scripts/render.sh OUT VIEW MODE SCENE THEME   one direction
#   scripts/render.sh OUT interact [THEME]        hover, press, focus and mid-flight frames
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

# One frame at `at` seconds into a run, by the frame writer (`--snap` encodes the same picture
# through a far slower path: twenty seconds a frame against a fraction of one).
frame() { # file at [args...]
  local file=$1 at=$2 tmp
  shift 2
  tmp=$(mktemp -d)
  # Three frames at 60 a second, ending on `at`: input that lands just before the moment has
  # been through a build and a layout by the frame that is kept.
  local from
  from=$(awk -v at="$at" 'BEGIN { s = at - 2 / 60; printf "%.4f", (s < 0 ? 0 : s) }')
  "$bin" "$@" --start "$from" --fps 60 --frames 3 --out "$tmp" >/dev/null 2>&1
  local last
  last=$(ls "$tmp"/frame_*.png | tail -1)
  mv "$last" "$file"
  rm -rf "$tmp"
}

one() { # view mode scene theme
  local dark=0; [ "$2" = dark ] && dark=1
  RUNE_THEME=$4 RUNE_DARK=$dark RUNE_VIEW=$1 frame "$out/$4-$2-$1-$3.png" 0.8 --scene "$3"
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

# States that only exist while something is happening: the pointer over a row, a button held
# down, the keyboard's ring, a tab indicator and a sheet caught mid-flight. One frame each, at
# a chosen moment of a scripted input, for one direction or all of them.
interact() { # theme
  local t=$1 tmp
  tmp=$(mktemp -d)
  shot() { # name view dark at script
    echo "$5" >"$tmp/$1.json"
    RUNE_THEME=$t RUNE_DARK=$3 RUNE_VIEW=$2 frame "$out/$t-$1.png" "$4" --scene view --script "$tmp/$1.json"
  }
  shot hover-row inbox 0 0.80 '[{"t":0.3,"type":"move","key":"row-rack"}]'
  shot hover-leaving inbox 0 1.04 '[{"t":0.3,"type":"move","key":"row-rack"},{"t":1.0,"type":"move","at":[30,780]}]'
  shot hover-nav inbox 1 0.80 '[{"t":0.3,"type":"move","key":"nav-sent"}]'
  shot press-button settings 0 0.60 '[{"t":0.3,"type":"down","key":"change-direction"}]'
  shot focus-ring settings 0 0.90 '[{"t":0.2,"type":"key","name":"Tab"},{"t":0.3,"type":"key","name":"Tab"},{"t":0.4,"type":"key","name":"Tab"},{"t":0.5,"type":"key","name":"Tab"},{"t":0.6,"type":"key","name":"Tab"},{"t":0.7,"type":"key","name":"Tab"},{"t":0.8,"type":"key","name":"Tab"}]'
  shot tab-midflight inbox 0 0.40 '[{"t":0.3,"type":"click","key":"tab-everything"}]'
  shot sheet-midflight runs 1 0.36 '[{"t":0.3,"type":"key","name":"c"}]'
  shot reply-midflight inbox 0 0.37 '[{"t":0.3,"type":"key","name":"r"}]'
  shot reply-open inbox 0 1.2 '[{"t":0.3,"type":"key","name":"r"}]'
  shot palette-midflight inbox 1 0.36 '[{"t":0.3,"type":"key","name":"k","cmd":true}]'
  shot toast-midflight inbox 0 0.40 '[{"t":0.3,"type":"key","name":"e"}]'
  shot cursor-midflight inbox 1 0.34 '[{"t":0.3,"type":"key","name":"j"},{"t":0.31,"type":"key","name":"j"},{"t":0.32,"type":"key","name":"j"}]'
  rm -rf "$tmp"
}

if [ "${2:-}" = interact ]; then
  if [ -n "${3:-}" ]; then
    interact "$3"
  else
    mapfile -t themes < <("$bin" --directions)
    for t in "${themes[@]}"; do interact "$t" & while [ "$(jobs -r | wc -l)" -ge 8 ]; do wait -n; done; done
    wait
  fi
  echo "$(find "$out" -name '*.png' | wc -l) frames in $out"
  exit 0
fi

case $# in
  1) sweep inbox light view; sweep runs dark view ;;
  3 | 4) sweep "$2" "$3" "${4:-view}" ;;
  5) one "$2" "$3" "$4" "$5"; echo "$out/$5-$3-$2-$4.png" ;;
  *) echo "usage: scripts/render.sh OUT [VIEW MODE [SCENE [THEME]]]" >&2; exit 2 ;;
esac
