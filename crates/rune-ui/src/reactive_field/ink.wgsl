@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    if (rune_param(0u) == 1.0) { return watercolor_wash(input); }
    if (rune_param(0u) == 2.0) { return riso(input); }
    if (rune_param(0u) == 3.0) { return vellum_gold(input); }
    let pt = input.uv * u_rune.size;
    var p = pt / 92.0;
    var weight = 0.54;
    var wash = 0.0;
    for (var i = 0; i < 4; i++) {
        wash += weight * noise(p);
        p = vec2<f32>(1.6*p.x - 1.23*p.y, 1.23*p.x + 1.6*p.y) + 7.1;
        weight *= 0.49;
    }
    let tooth = grain(floor(pt * 1.6)) - 0.5;
    let d = rune_param(1u) * 1.08 - 0.04 - (0.55*input.uv.x + 0.45*wash + tooth*0.018);
    let tide = 1.0 - smoothstep(0.0, 0.023, abs(d - 0.009));
    let pigment = rune_linear_to_srgb(vec3<f32>(rune_param(2u), rune_param(3u), rune_param(4u)));
    let ground = rune_linear_to_srgb(vec3<f32>(rune_param(6u), rune_param(7u), rune_param(8u)));
    let ink = mix(pigment, ground, wash*0.78) * (1.0 - tide*0.35);
    return rune_from_srgb(vec4<f32>(ink + tooth*0.055, smoothstep(-0.005,0.006,d)));
}
