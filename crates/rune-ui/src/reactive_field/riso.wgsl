fn drum(pt: vec2<f32>, axis: vec2<f32>, coverage: f32) -> f32 {
    let plate = vec2<f32>(dot(pt,axis),dot(pt,vec2<f32>(-axis.y,axis.x)));
    let d = length(fract(plate/5.5)-0.5);
    let radius = sqrt(coverage*0.31831);
    let aa = 0.08/u_rune.scale;
    return (1.0-smoothstep(radius-aa,radius+aa,d))*(0.84+0.16*grain(floor(plate*1.5)));
}
fn riso(input: RuneShaderIn) -> vec4<f32> {
    let pt = input.uv*u_rune.size;
    let q = input.uv;
    let edge = min(q,1.0-q);
    let stock = select(rgb(244,239,226),rgb(19,17,24),night());
    let blue = select(rgb(0,120,191),rgb(54,214,231),night());
    let pink = select(rgb(255,72,176),rgb(255,77,166),night());
    let a = drum(pt,vec2<f32>(0.965926,0.258819),0.26+0.19*q.y);
    let b = drum(pt-vec2<f32>(0.85,0.65),vec2<f32>(0.258819,0.965926),0.46-0.23*q.y);
    // Multiply the two ink transmissions. Fluorescent pink returns red
    // even over a fully cyan plate; the overlap traps to violet #2d1678.
    let white = vec3<f32>(1.0);
    let transmission = mix(white,blue,a)*mix(white,pink,b);
    let trap = rgb(45,-11.88,-11.83)*a*b;
    let multiply = transmission + (stock-white)*(1.0-a)*(1.0-b) + trap;
    let screen = 1.0-(1.0-stock)*(1.0-a*blue)*(1.0-b*pink);
    let fringe = 1.0-smoothstep(0.0,0.115,min(edge.x,edge.y));
    let strength = select(0.032+0.20*fringe,rune_param(2u),rune_param(2u)>0.0);
    return rune_from_srgb(vec4<f32>(select(multiply,screen,night()),strength));
}
