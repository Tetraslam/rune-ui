@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    let uv = input.uv;
    let lens = uv - 0.5;
    let point = vec2<f32>(rune_param(0u), rune_param(1u));
    let p = (uv - point) * u_rune.size / max(1.0, u_rune.size.y);
    let r = dot(lens,lens);
    let band = p.x * 0.48 + p.y + 0.88*r;
    let box = (1.0 - smoothstep(0.075,0.15,abs(band))) * exp(-1.5*dot(p,p));
    let ray = exp(-52.0 * abs(band - 0.16));
    let edge = min(uv, 1.0-uv) * u_rune.size;
    let rim = exp(-min(edge.x, edge.y)*0.63);
    let bloom = exp(-3.1*dot(p,p));
    let base = mix(vec3<f32>(0.12,0.24,0.34),vec3<f32>(0.025,0.065,0.13),uv.y);
    let sky = vec3<f32>(0.43,0.94,1.0) * (0.33*bloom + 0.18*ray + 0.28*rim);
    return rune_from_srgb(vec4<f32>(base + sky + vec3<f32>(0.36,0.34,0.32)*box, 1));
}
