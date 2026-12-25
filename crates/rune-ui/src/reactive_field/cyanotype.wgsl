fn grid(pt: vec2<f32>, spacing: f32) -> vec2<f32> {
    return abs(fract(pt/spacing+0.5)-0.5)*spacing;
}
fn pen(d: vec2<f32>, width: f32) -> f32 {
    return clamp((width-min(d.x,d.y))*u_rune.scale+0.5,0.0,1.0);
}
fn cyanotype(input: RuneShaderIn) -> vec4<f32> {
    let pt = input.uv*u_rune.size;
    let vignette = smoothstep(0.23,0.72,length(input.uv-0.5));
    let center = select(rgb(244,248,252),rgb(8,41,84),night());
    let margin = select(rgb(233,240,247),rgb(5,29,61),night());
    let coating = paper(pt/vec2<f32>(64.0,191.0))-0.5;
    let stock = mix(center,margin,vignette)*(1.0+0.09*coating)+(grain(floor(pt*1.5))-0.5)*0.026;
    let major = grid(pt-16.0,200.0);
    let datum = pen(major,0.83)*(1.0-smoothstep(4.5,5.5,max(major.x,major.y)));
    let thin = max(0.11*pen(grid(pt,8.0),0.25),0.24*pen(grid(pt-16.0,40.0),0.33));
    let alpha = max(thin,max(0.40*pen(major,0.5),datum));
    let ink = select(rgb(10,79,168),rgb(187,224,255),night());
    return rune_from_srgb(vec4<f32>(mix(stock,ink,alpha),1.0));
}
