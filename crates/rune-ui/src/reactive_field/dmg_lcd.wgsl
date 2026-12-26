// Quantize pitch in device pixels so fractional scales never beat against the grid.
fn dmg_lcd(input: RuneShaderIn) -> vec4<f32> {
    let pitch = select(3u, 4u, u_rune.scale >= 1.25);
    let cell = vec2<u32>(input.uv * u_rune.size * u_rune.scale) % vec2<u32>(pitch);
    let gap = any(cell == vec2<u32>(0u));
    let glass = 1.0 - smoothstep(0.0, 0.85, length(input.uv));
    let base = select(rgb(196,207,161), rgb(11,26,22), night());
    let ink = select(rgb(48,98,48), rgb(120,200,160), night());
    let reflection = select(rgb(255,255,216), rgb(182,240,208), night());
    let dots = mix(base, ink, select(0.0, select(0.065,0.035,night()), gap));
    return rune_from_srgb(vec4<f32>(mix(dots, reflection, glass * select(0.13,0.04,night())), 1.0));
}
