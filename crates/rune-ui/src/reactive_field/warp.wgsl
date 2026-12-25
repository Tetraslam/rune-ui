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

@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    let cell = floor((input.uv - 0.5) * u_rune.size * vec2<f32>(0.4, -0.4));
    var p = 0.003 * ((cell + 0.5) * 2.5 + 0.5);
    let t = rune_param(0u);
    for (var j = 1; j <= 5; j++) {
        let i = f32(j);
        p.x += (0.6 / i) * cos(2.5 * i * p.y + t);
        p.y += (0.6 / i) * cos(1.5 * i * p.x + t);
    }
    let a = 0.15 / max(0.001, abs(sin(t - p.y - p.x)));
    let on = smoothstep(0.02, 1.0, a) + f32(rank8(vec2<i32>(cell))) / 64.0 >= 1.0;
    let front = select(vec3<f32>(15,26,36), vec3<f32>(26,74,58), rune_param(1u) > 0.5);
    return rune_from_srgb(vec4<f32>(select(vec3<f32>(7,9,13), front, on) / 255.0, 1));
}
