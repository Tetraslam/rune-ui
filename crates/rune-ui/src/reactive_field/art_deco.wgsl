// Fold the four spandrels onto one quadrant. All measurements are in points,
// so the fluting stays circular on wide windows and stops before the copy.
fn art_deco(input: RuneShaderIn) -> vec4<f32> {
    let q = min(input.uv, 1.0 - input.uv) * u_rune.size;
    let stone = select(rgb(244,239,228), rgb(14,16,19), night());
    let metal = select(rgb(156,116,50), rgb(216,176,92), night());
    let r = length(q);
    if (r >= 160.0) { return rune_from_srgb(vec4<f32>(stone, 1)); }
    let fade = 1.0 - smoothstep(24.0, 160.0, r);
    let fan = 0.5 + 0.5 * cos(32.0 * atan2(q.y, max(0.001, q.x)));
    let rays = smoothstep(12.0, 28.0, r) * (0.035 * fan + 0.065 * pow(fan, 12.0));
    let edge = min(q.x, q.y);
    let step_edge = max(edge, min(max(q.x,q.y) - 12.0, edge + 6.0));
    let d = min(abs(step_edge - 9.0), abs(step_edge - 12.0));
    let glint = (1.0 - smoothstep(0.15, 0.85, d)) * (0.24 + 0.14 * cos(0.08 * r));
    return rune_from_srgb(vec4<f32>(mix(stone, metal, fade * (rays + glint)), 1));
}
