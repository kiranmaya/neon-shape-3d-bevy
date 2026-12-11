#import bevy_pbr::forward_io::VertexOutput

struct LaserWallUniforms {
    color_core: vec4<f32>,
    color_mid: vec4<f32>,
    color_outer: vec4<f32>,
    params: vec4<f32>, // x = time, y = pulse, z = unused, w = unused
};

@group(2) @binding(0) var<uniform> mat: LaserWallUniforms;

fn hash2(p_in: vec2<f32>) -> f32 {
    var p = fract(p_in * vec2<f32>(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f_raw = fract(p);
    let f = f_raw * f_raw * (3.0 - 2.0 * f_raw);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

fn fbm2(p: vec2<f32>) -> f32 {
    return noise2(p) * 0.66 + noise2(p * 2.08) * 0.34;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.params.x;
    let pulse = mat.params.y;
    let uv = in.uv;

    let edge_fade_x = smoothstep(0.0, 0.06, uv.x) * smoothstep(1.0, 0.94, uv.x);
    let edge_fade_y = smoothstep(0.0, 0.14, uv.y) * smoothstep(1.0, 0.86, uv.y);

    let n1 = fbm2(vec2<f32>(uv.x * 5.0 - time * 2.4, uv.y * 3.5));
    let n2 = fbm2(vec2<f32>(uv.x * 8.0 + time * 3.1, uv.y * 5.0 - time * 1.1));

    let arc1 = abs(uv.y - (0.50 + 0.18 * (n1 - 0.5) + 0.08 * sin(uv.x * 12.0 - time * 9.0)));
    let arc2 = abs(uv.y - (0.28 + 0.14 * (n2 - 0.5) + 0.05 * cos(uv.x * 15.0 + time * 11.0)));
    let arc3 = abs(uv.y - (0.74 + 0.14 * (n1 - 0.5) - 0.05 * sin(uv.x * 10.0 - time * 7.5)));

    let beam = 0.022 / (arc1 + 0.016) + 0.015 / (arc2 + 0.018) + 0.015 / (arc3 + 0.018);
    let curtain = (0.30 + 0.60 * n1 * n2) * edge_fade_y;

    let base_rail = exp(-abs(uv.y - 0.10) * 18.0) * 0.85;
    let top_rail  = exp(-abs(uv.y - 0.88) * 18.0) * 0.75;

    var intensity = (beam * 0.65 + curtain * 0.48 + base_rail + top_rail) * edge_fade_x;
    intensity *= (1.0 + 0.14 * sin(time * 18.0 + in.world_position.x * 3.0) + pulse * 0.9);

    var col = mix(mat.color_outer.rgb, mat.color_mid.rgb, clamp(intensity * 0.62, 0.0, 1.0));
    col = mix(col, mat.color_core.rgb, smoothstep(1.0, 2.2, intensity));

    let alpha = clamp(intensity * 0.84, 0.0, 1.0);
    return vec4<f32>(col * 1.35, alpha);
}
