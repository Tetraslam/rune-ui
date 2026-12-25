fn grain(p: vec2<f32>) -> f32 {
    var h = fract(p.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    h += dot(h, h.yzx + 33.33);
    return fract((h.x + h.y) * h.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2<f32>(0), vec2<f32>(1), fract(p));
    return mix(mix(grain(i), grain(i + vec2<f32>(1,0)), f.x),
               mix(grain(i + vec2<f32>(0,1)), grain(i + 1.0), f.x), f.y);
}
@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    let pt = input.uv * u_rune.size;
    var p = pt / 92.0;
    var weight = 0.51;
    var wash = 0.0;
    for (var i = 0; i < 6; i++) {
        wash += weight * noise(p);
        p = vec2<f32>(1.6*p.x - 1.23*p.y, 1.23*p.x + 1.6*p.y) + 7.1;
        weight *= 0.49;
    }
    let tooth = grain(floor(pt * 1.6)) - 0.5;
    let d = rune_param(0u) * 1.08 - 0.04 - (0.55*input.uv.x + 0.45*wash + tooth*0.018);
    let tide = 1.0 - smoothstep(0.0, 0.023, abs(d - 0.009));
    let pigment = rune_linear_to_srgb(vec3<f32>(rune_param(1u), rune_param(2u), rune_param(3u)));
    let ground = rune_linear_to_srgb(vec3<f32>(rune_param(5u), rune_param(6u), rune_param(7u)));
    let ink = mix(pigment, ground, wash*0.78) * (1.0 - tide*0.35);
    return rune_from_srgb(vec4<f32>(ink + tooth*0.055, smoothstep(-0.005,0.006,d)));
}
