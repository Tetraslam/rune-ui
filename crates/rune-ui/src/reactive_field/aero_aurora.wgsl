fn ribbon(d: f32) -> f32 {
    return exp(-abs(d)*10.0)*(0.29+0.71*smoothstep(-0.003,0.003,d));
}
fn aero_aurora(input: RuneShaderIn) -> vec4<f32> {
    let p = input.uv;
    let sky = mix(rgb(94,184,242),rgb(217,244,250),smoothstep(0.0,0.65,p.y));
    let day = mix(sky,rgb(201,240,221),smoothstep(0.65,1.0,p.y));
    let sea = mix(rgb(3,19,30),rgb(6,76,74),p.y);
    let first = ribbon(p.y-0.5-0.25*sin(p.x*4.1+1.0));
    let second = ribbon(0.61-p.y-0.24*sin(p.x*4.7-1.9));
    let air = mix(select(day,sea,night()),select(rgb(254,255,255),rgb(19,125,140),night()),0.51*first+0.37*second);
    let bubbles = disc(p,vec2<f32>(0.08,0.20),54.0)+disc(p,vec2<f32>(0.14,0.25),15.0)+disc(p,vec2<f32>(0.91,0.76),32.0);
    return rune_from_srgb(vec4<f32>(air+0.105*bubbles,1.0));
}
