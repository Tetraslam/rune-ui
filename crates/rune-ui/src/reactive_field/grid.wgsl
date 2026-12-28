// Drafting rules, one device pixel wide at every scale.
// 0 pitch in points | 1 ink rgba (linear)
@fragment fn fs_main(input: RuneShaderIn) -> @location(0) vec4<f32> {
    let pitch = max(2.0, round(rune_param(0u) * u_rune.scale));
    let px = vec2<u32>(input.uv * u_rune.pixel_size);
    let cell = px % vec2<u32>(u32(pitch));
    let ruled = min(cell.x, cell.y) == 0u;
    let ink = rune_linear_to_srgb(vec3<f32>(rune_param(1u), rune_param(2u), rune_param(3u)));
    return rune_from_srgb(vec4<f32>(ink, select(0.0, rune_param(4u), ruled)));
}
