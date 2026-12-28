> Historical V1 results. These timings do not describe V2.

# 120 Hz frame timings

20 / 20 app/scale pairs passed across 42,462 warm frames on a single commit (`07e0af2`). Showcase at 1.25× came closest to the CPU limit (8.027 ms CPU p99); Atelier at 1.25× came closest to the GPU limit (7.679 ms GPU p99).

Intel Core Ultra 9 285H, Intel(R) Graphics (ARL), Vulkan. Headless release build at 1280 × 800 logical points (1600 × 1000 and 1920 × 1200 pixels). One GPU worker, one cell at a time, with the adapter reserved for this suite.

Each row pools three passes over the app's [interaction tapes](../tools/rune-ui-lab/src/tape.rs). The [lab](../tools/rune-ui-lab/src/gpu.rs) mounts each case and primes up to four additional frames before the first action. Cold is the first frame of the first case in a fresh process, not a cleared driver cache. Frame counts exclude priming and match across CPU and GPU. Times are milliseconds, rounded to 0.001 ms.

The budget is **< 8.33 ms** for each warm p99 independently. This measures CPU work and GPU execution, not presentation latency or a guarantee that every frame met the deadline.

| App | Theme | Scale | Frames | CPU p50 | CPU p99 | GPU p50 | GPU p99 | Cold CPU | Cold GPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| showcase | lens light | 1.25× | 2865 | 1.660 | 8.027 | 2.593 | 4.244 | 53.067 | 5.669 |
| showcase | lens light | 1.5× | 2865 | 1.274 | 6.409 | 2.918 | 5.149 | 47.521 | 3.865 |
| kaleidoscope | lens dark | 1.25× | 1539 | 0.984 | 4.653 | 2.408 | 2.997 | 52.006 | 2.186 |
| kaleidoscope | lens dark | 1.5× | 1539 | 1.274 | 6.561 | 2.920 | 3.619 | 54.458 | 3.168 |
| telemetry | evangelion-nerv dark | 1.25× | 2322 | 0.651 | 3.664 | 0.689 | 1.265 | 42.327 | 0.573 |
| telemetry | evangelion-nerv dark | 1.5× | 2322 | 0.764 | 4.226 | 1.175 | 1.850 | 44.908 | 1.321 |
| folio | editorial-grandeur light | 1.25× | 1761 | 0.681 | 2.881 | 0.520 | 1.684 | 35.268 | 0.257 |
| folio | editorial-grandeur light | 1.5× | 1761 | 0.756 | 2.977 | 0.638 | 2.337 | 35.635 | 0.351 |
| meridian | hardware-specimen dark | 1.25× | 1614 | 1.807 | 5.916 | 1.690 | 2.461 | 33.712 | 2.382 |
| meridian | hardware-specimen dark | 1.5× | 1614 | 1.726 | 6.427 | 2.351 | 3.116 | 34.777 | 3.363 |
| atelier | braun-functionalism dark | 1.25× | 1506 | 1.743 | 7.717 | 4.711 | 7.679 | 38.055 | 5.920 |
| atelier | braun-functionalism dark | 1.5× | 1506 | 1.813 | 7.865 | 4.613 | 6.994 | 40.468 | 5.597 |
| synth | braun-functionalism light | 1.25× | 2052 | 1.183 | 5.801 | 1.167 | 3.653 | 36.612 | 0.847 |
| synth | braun-functionalism light | 1.5× | 2052 | 1.519 | 6.946 | 1.592 | 4.961 | 37.084 | 1.754 |
| ledger | braun-functionalism light | 1.25× | 2382 | 1.645 | 5.790 | 0.986 | 3.257 | 33.336 | 0.820 |
| ledger | braun-functionalism light | 1.5× | 2382 | 1.824 | 5.990 | 1.129 | 4.264 | 34.493 | 1.125 |
| loom | braun-functionalism light | 1.25× | 2376 | 1.838 | 6.178 | 1.605 | 3.700 | 37.496 | 2.345 |
| loom | braun-functionalism light | 1.5× | 2376 | 1.937 | 7.065 | 2.125 | 4.971 | 38.872 | 3.261 |
| deck | braun-functionalism light | 1.25× | 2814 | 1.264 | 4.714 | 1.536 | 3.145 | 35.132 | 2.277 |
| deck | braun-functionalism light | 1.5× | 2814 | 1.575 | 6.504 | 1.967 | 4.104 | 37.200 | 3.217 |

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
