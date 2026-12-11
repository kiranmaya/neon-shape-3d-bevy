#import bevy_pbr::forward_io::VertexOutput

struct CosmicFloorUniforms {
    color_a: vec4<f32>,
    color_b: vec4<f32>,
    bg_color: vec4<f32>,
    params: vec4<f32>, // x = time
};

@group(2) @binding(0) var<uniform> mat: CosmicFloorUniforms;

fn hash2(p_in: vec2<f32>) -> f32 {
    var p = fract(p_in * vec2<f32>(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f_raw = fract(p);
    let f = f_raw * f_raw * (3.0 - 2.0 * f_raw);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), f.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), f.x),
        f.y
    );
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.params.x;
    let wp_xz = in.world_position.xz;
    var p = wp_xz * 0.42;
    p.y += time * 0.14;

    let fw = max(fwidth(p), vec2<f32>(0.001));
    let grid = abs(fract(p - 0.5) - 0.5) / fw;
    let line = 1.0 - min(min(grid.x, grid.y), 1.0);

    let dist = length(wp_xz);
    let radial_fade = exp(-dist * 0.045);
    let horizon_glow = exp(-abs(dist - 22.0) * 0.12) * 0.35;

    let neb = noise2(wp_xz * 0.09 + vec2<f32>(time * 0.03, -time * 0.02));
    let neb_col = mix(mat.color_b.rgb, mat.color_a.rgb, neb) * (neb * neb) * 0.34 * radial_fade;

    let pulse_d = abs(fract(dist * 0.08 - time * 0.12) - 0.5);
    let pulse = max(0.0, 1.0 - pulse_d * 10.0);
    let pulse_sq = (pulse * pulse) * 0.22 * radial_fade;

    let line_col = mix(
        mat.color_b.rgb,
        mat.color_a.rgb,
        clamp(0.5 + 0.5 * sin(wp_xz.x * 0.12 + time * 0.4), 0.0, 1.0)
    );
    let col = neb_col + line_col * (line * 0.48 * radial_fade + pulse_sq) + mat.color_a.rgb * horizon_glow;
    let alpha = clamp(
        (line * 0.62 + neb * 0.30 + horizon_glow + pulse_sq) * smoothstep(42.0, 8.0, dist),
        0.0,
        0.88
    );
    return vec4<f32>(col, alpha);
}
