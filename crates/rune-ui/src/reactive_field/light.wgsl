@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    if (rune_param(0u) == 1.0) { return lens_atmosphere(input); }
    if (rune_param(0u) == 2.0) { return aero_aurora(input); }
    let uv = input.uv;
    let lens = uv - 0.5;
    let point = vec2<f32>(rune_param(1u), rune_param(2u));
    let p = (uv - point) * u_rune.size / max(1.0, u_rune.size.y);
    let r = dot(lens,lens);
    let band = p.x * 0.48 + p.y + 0.88*r;
    let box = (1.0 - smoothstep(0.075,0.15,abs(band))) * exp(-1.5*dot(p,p));
    let ray = exp(-52.0 * abs(band - 0.16));
    let edge = min(uv, 1.0-uv) * u_rune.size;
    let rim = exp(-min(edge.x, edge.y)*0.63);
    let bloom = exp(-3.1*dot(p,p));
    let ground = rune_linear_to_srgb(vec3<f32>(rune_param(3u), rune_param(4u), rune_param(5u)));
    let tint = rune_linear_to_srgb(vec3<f32>(rune_param(7u), rune_param(8u), rune_param(9u)));
    let base = mix(ground,tint,0.32*(1.0-uv.y));
    let sky = tint * (0.33*bloom + 0.18*ray + 0.28*rim);
    let rgb = clamp(base + sky + 0.36*box, vec3<f32>(0.0), vec3<f32>(1.0));
    return rune_from_srgb(vec4<f32>(rgb, 1));
}
