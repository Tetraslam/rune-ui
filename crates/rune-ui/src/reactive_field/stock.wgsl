fn grain(p: vec2<f32>) -> f32 {
    var h = fract(p.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    h += dot(h, h.yzx + 33.33);
    return fract((h.x + h.y) * h.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2<f32>(0), vec2<f32>(1), fract(p));
    return mix(mix(grain(i), grain(i + vec2<f32>(1,0)), f.x),
               mix(grain(i + vec2<f32>(0,1)), grain(i + 1.0), f.x), f.y);
}
fn night() -> bool { return rune_param(1u) > 0.5; }
fn rgb(r: f32, g: f32, b: f32) -> vec3<f32> { return vec3<f32>(r,g,b) / 255.0; }
fn paper(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(1.68*p.x - 1.27*p.y, 1.27*p.x + 1.68*p.y);
    return 0.57*noise(p) + 0.29*noise(q) + 0.14*noise(p*4.3);
}
fn disc(p: vec2<f32>, center: vec2<f32>, radius: f32) -> f32 {
    let d = length((p-center)*u_rune.size) / radius;
    return (1.0-smoothstep(0.76,1.14,d)) * (0.67 + 0.33*smoothstep(0.5,0.88,d));
}
