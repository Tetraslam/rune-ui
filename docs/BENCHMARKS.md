# 120 Hz frame timings

20 / 20 app/scale pairs passed across 42,462 warm frames. Atelier at 1.5× came closest to the limit: 8.237 ms CPU p99, with 14 of 1,506 CPU frames over 1/120 s.

Intel Core Ultra 9 285H, Intel(R) Graphics (ARL), Vulkan. Headless release build at 1280 × 800 logical points (1600 × 1000 and 1920 × 1200 pixels). One GPU worker, one cell at a time, with the adapter reserved for this suite.

Each row pools three passes over the app's [interaction tapes](../tools/rune-ui-lab/src/tape.rs). The [lab](../tools/rune-ui-lab/src/gpu.rs) mounts each case and primes up to four additional frames before the first action. Cold is the first frame of the first case in a fresh process, not a cleared driver cache. Frame counts exclude priming and match across CPU and GPU. Times are milliseconds, rounded to 0.001 ms.

The budget is **< 8.33 ms** for each warm p99 independently. This measures CPU work and GPU execution, not presentation latency or a guarantee that every frame met the deadline.

| App | Theme | Scale | Frames | CPU p50 | CPU p99 | GPU p50 | GPU p99 | Cold CPU | Cold GPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| showcase | lens light | 1.25× | 2865 | 1.402 | 7.230 | 2.831 | 4.375 | 49.820 | 3.930 |
| showcase | lens light | 1.5× | 2865 | 1.542 | 8.004 | 3.014 | 4.973 | 56.111 | 4.258 |
| kaleidoscope | lens dark | 1.25× | 1539 | 1.112 | 5.118 | 2.583 | 3.270 | 60.028 | 2.121 |
| kaleidoscope | lens dark | 1.5× | 1539 | 1.137 | 5.477 | 2.963 | 3.685 | 50.079 | 3.321 |
| telemetry | evangelion-nerv dark | 1.25× | 2322 | 0.771 | 4.730 | 0.723 | 1.421 | 60.194 | 0.579 |
| telemetry | evangelion-nerv dark | 1.5× | 2322 | 0.698 | 4.368 | 1.264 | 1.861 | 45.237 | 1.484 |
| folio | editorial-grandeur light | 1.25× | 1761 | 0.586 | 2.178 | 0.431 | 1.649 | 33.520 | 0.164 |
| folio | editorial-grandeur light | 1.5× | 1761 | 0.580 | 2.457 | 0.640 | 2.296 | 36.166 | 0.369 |
| meridian | hardware-specimen dark | 1.25× | 1614 | 1.818 | 6.119 | 1.695 | 2.370 | 35.153 | 2.311 |
| meridian | hardware-specimen dark | 1.5× | 1614 | 1.755 | 6.622 | 2.347 | 3.028 | 36.051 | 3.242 |
| atelier | braun-functionalism dark | 1.25× | 1506 | 1.877 | 8.044 | 3.736 | 5.526 | 39.542 | 3.766 |
| atelier | braun-functionalism dark | 1.5× | 1506 | 1.724 | 8.237 | 4.708 | 6.882 | 40.991 | 5.382 |
| synth | braun-functionalism light | 1.25× | 2052 | 1.416 | 6.795 | 1.197 | 3.554 | 36.837 | 0.617 |
| synth | braun-functionalism light | 1.5× | 2052 | 1.422 | 6.715 | 1.571 | 4.827 | 37.001 | 1.747 |
| ledger | braun-functionalism light | 1.25× | 2382 | 1.155 | 3.713 | 0.649 | 3.203 | 24.501 | 0.294 |
| ledger | braun-functionalism light | 1.5× | 2382 | 1.488 | 5.033 | 1.131 | 4.264 | 28.934 | 1.104 |
| loom | braun-functionalism light | 1.25× | 2376 | 1.500 | 4.878 | 1.604 | 3.762 | 37.449 | 2.198 |
| loom | braun-functionalism light | 1.5× | 2376 | 1.899 | 6.311 | 2.125 | 4.800 | 38.293 | 3.030 |
| deck | braun-functionalism light | 1.25× | 2814 | 1.550 | 6.288 | 1.518 | 3.130 | 34.581 | 2.282 |
| deck | braun-functionalism light | 1.5× | 2814 | 1.541 | 6.036 | 1.989 | 4.101 | 37.105 | 3.291 |

## What changed

We reran both scales for Atelier and Synth after optimization.

- Atelier's initial CPU/GPU p99 was 8.424/8.488 ms at 1.25× and 8.569/8.700 ms at 1.5×. Blueprint Quick Look drew the assembly behind an opaque sheet and again in four projections. Skipping fully covered bodies and sizing ring meshes by projected radius cut peak instances from 11,475 to 7,526.
- Synth's initial 1.5× CPU/GPU p99 was 9.082/8.444 ms. The scope now reuses its first period. Both plots retain full measurement samples but draw line segments within 0.1 pt of those samples. Peak instances fell from 9,007 to 6,002.

## Reproduce

Showcase uses Lens Light for comparison with the README. The other apps use their registered themes. The lab selects each app's native light or dark appearance. Set `VK_DRIVER_FILES` to the Intel Vulkan manifest on your host.

```sh
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/intel_icd.json
out=/tmp/opencode/w16b-bench
mkdir -p "$out"
cargo build --release -p rune-ui-lab
for app in showcase kaleidoscope telemetry folio meridian atelier synth ledger loom deck; do
  case "$app" in
    showcase|kaleidoscope) theme=lens ;;
    telemetry) theme=evangelion-nerv ;;
    folio) theme=editorial-grandeur ;;
    meridian) theme=hardware-specimen ;;
    atelier|synth|ledger|loom|deck) theme=braun-functionalism ;;
  esac
  for scale in 1.25 1.5; do
    case "$scale" in 1.25) dpi=125 ;; 1.5) dpi=150 ;; esac
    target/release/rune-ui-lab bench --app "$app" --theme "$theme" \
      --runs 3 --jobs 1 --scale "$scale" --json "$out/$app-$dpi.json"
  done
done
```
