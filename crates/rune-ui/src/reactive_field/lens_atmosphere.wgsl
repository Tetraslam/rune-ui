fn pane(x: f32, width: f32, blur: f32) -> f32 {
    return 1.0-smoothstep(width-blur,width+blur,abs(x));
}
fn lens_atmosphere(input: RuneShaderIn) -> vec4<f32> {
    let p = input.uv;
    let u = p.x - 0.44*p.y;
    let blur = 0.019+0.077*p.y;
    let row = pane(p.y-0.065,0.14,blur)+pane(p.y-0.39,0.135,blur);
    let col = pane(u-0.075,0.097,blur)+pane(u-0.31,0.105,blur);
    let beams = row*col*(1.0-p.y)*(1.0-p.y);
    let orbs = 0.115*disc(p,vec2<f32>(0.321,0.835),34.0)+0.15*disc(p,vec2<f32>(0.366,0.79),14.0)
             + 0.10*disc(p,vec2<f32>(0.454,0.018),40.0)+0.31*disc(p,vec2<f32>(0.96,0.22),23.0);
    let light = select(rgb(255,243,202),rgb(138,202,255),night());
    let lantern = select(rgb(255,254,245),rgb(255,168,76),night());
    let glow = 1.0-smoothstep(0.0,0.76,length(p-vec2<f32>(0.12,0.04)));
    let a = (beams+glow)*select(0.46,0.16,night());
    return rune_from_srgb(vec4<f32>(mix(light,lantern,orbs/max(a+orbs,0.001)),a+orbs));
}
