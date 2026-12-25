fn watercolor_wash(input: RuneShaderIn) -> vec4<f32> {
    let pt = input.uv*u_rune.size;
    let edge = min(pt,u_rune.size-pt);
    let depth = min(edge.x,edge.y);
    if (depth > 152.0) { return vec4<f32>(0.0); }
    let tooth = grain(floor(pt*1.6))-0.5;
    let pool = paper(pt/96.0);
    let reach = 18.0+105.0*pool+20.0*paper(pt/13.0)+tooth*4.0;
    let d = depth/reach;
    let tide = 1.0-smoothstep(0.0,0.037,abs(d-0.86));
    let sediment = 0.65+0.53*noise(pt/2.7)+0.4*tooth;
    let wet = (1.0-smoothstep(0.0,0.88,d))*(0.12+0.36*pool)+0.063*tide;
    let viridian = select(rgb(36,80,126),rgb(45,102,88),night());
    let ochre = select(rgb(196,128,41),rgb(201,148,66),night());
    let crimson = select(rgb(179,62,35),rgb(168,66,50),night());
    let hue = paper(pt/189.0+7.0);
    let pigment = mix(mix(viridian,ochre,smoothstep(0.34,0.57,hue)),crimson,smoothstep(0.57,0.73,hue));
    return rune_from_srgb(vec4<f32>(pigment,wet*sediment));
}
