// Ordered 8x8 Bayer warp.
// 0 mode (0 field, 1 print) | 1 phase | 2 edge or strength | 3 back or ink
// 7 dormant | 11 lit | 15 reading reserve
fn rank8(c: vec2<i32>) -> u32 {
    let bits = bitcast<vec2<u32>>(c);
    var rank = 0u;
    for (var j = 0u; j < 3u; j++) {
        let x = (bits.x >> j) & 1u;
        let y = (bits.y >> j) & 1u;
        rank = rank * 4u + 2u * (x ^ y) + y;
    }
    return rank;
}
fn ink_at(i: u32) -> vec3<f32> {
    return rune_linear_to_srgb(vec3<f32>(rune_param(i), rune_param(i + 1u), rune_param(i + 2u)));
}

@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    // Cells are whole device pixels, so every dot is the same size at 1.25x and 1.5x.
    let edge_px = max(1.0, round(2.5 * u_rune.scale));
    let from_centre = input.uv * u_rune.pixel_size - floor(u_rune.pixel_size * 0.5);
    let cell = floor(from_centre * vec2<f32>(1.0, -1.0) / edge_px);
    var p = 0.003 * ((cell + 0.5) * 2.5 + 0.5);
    let t = rune_param(1u);
    for (var j = 1; j <= 5; j++) {
        let i = f32(j);
        p.x += (0.6 / i) * cos(2.5 * i * p.y + t);
        p.y += (0.6 / i) * cos(1.5 * i * p.x + t);
    }
    let a = 0.15 / max(0.001, abs(sin(t - p.y - p.x)));
    let on = smoothstep(0.02, 1.0, a) + f32(rank8(vec2<i32>(cell))) / 64.0 >= 1.0;
    let edge = clamp(rune_param(2u), 0.0, 1.0);
    let back = ink_at(3u);
    if (rune_param(0u) == 1.0) {
        return rune_from_srgb(vec4<f32>(back, select(0.0, edge, on)));
    }
    // Quiet the dots under the instruction and the extension list.
    let offset = (input.uv - vec2<f32>(0.5, 0.65)) * u_rune.size;
    let distance = length(offset / vec2<f32>(160.0, 75.0));
    let strength = mix(1.0, mix(0.12, 1.0, smoothstep(0.6, 1.45, distance)), rune_param(15u));
    let front = mix(back, mix(ink_at(7u), ink_at(11u), edge), strength);
    return rune_from_srgb(vec4<f32>(select(back, front, on), 1.0));
}
