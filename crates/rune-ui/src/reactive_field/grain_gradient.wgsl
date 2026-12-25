fn grain_gradient(input: RuneShaderIn) -> vec4<f32> {
    let p = input.uv;
    let cell = floor(p*u_rune.size/2.5);
    let bayer = (f32(rank8(vec2<i32>(cell))) + 0.5)/64.0;
    let top = mix(select(rgb(146,221,194),rgb(10,62,44),night()),select(rgb(157,222,243),rgb(26,58,74),night()),p.x);
    let foot = mix(select(rgb(176,225,237),rgb(13,40,59),night()),select(rgb(187,232,209),rgb(22,55,32),night()),p.x);
    let q = abs(p-0.5)*2.0;
    let field = dot(q,q)*0.37 + 0.14*(noise(cell/66.0)-0.5);
    let band = floor(max(0.0,field)*3.0+bayer)/3.0;
    return rune_from_srgb(vec4<f32>(mix(top,foot,p.y),band*0.86));
}
