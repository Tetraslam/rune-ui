fn vellum_gold(input: RuneShaderIn) -> vec4<f32> {
    let p = input.uv;
    let pt = p*u_rune.size;
    let edge = min(pt,u_rune.size-pt);
    let d = min(edge.x,edge.y);
    let initial = rune_param(2u)>0.5;
    let center = select(rgb(246,236,212),rgb(30,24,17),night());
    let margin = select(rgb(230,213,175),rgb(20,16,11),night());
    let tooth = grain(floor(pt*1.4))-0.5;
    let skin = paper(pt/78.0)-0.5;
    let patina = smoothstep(0.23,0.68,length(p-0.5)+skin*0.19);
    let stock = mix(center,margin,patina)+0.047*skin+0.023*tooth;
    let inset = select(3.5,1.0,initial);
    let rule = min(abs(d-inset)-0.78,abs(d-inset-3.5)-0.32);
    let bezel = clamp(0.5-rule*u_rune.scale,0.0,1.0);
    if (bezel == 0.0) { return rune_from_srgb(vec4<f32>(stock,1.0)); }
    let glint = dot(p,vec2<f32>(0.91,0.37))-rune_param(3u)*0.91-rune_param(4u)*0.37;
    let hammer = 0.12*(noise(pt/2.0)-0.5)+0.04*tooth;
    let metal = mix(rgb(157,95,19),rgb(245,197,75),0.56+hammer+0.36*sin(19.0*glint));
    let gold = mix(metal,rgb(255,251,194),exp(-92.0*(glint+hammer)*(glint+hammer)));
    return rune_from_srgb(vec4<f32>(mix(stock,gold,bezel),1.0));
}
