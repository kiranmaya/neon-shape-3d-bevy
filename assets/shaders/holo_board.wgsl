#import bevy_pbr::forward_io::VertexOutput

struct HoloBoardUniforms {
    grid_color: vec4<f32>,
    accent_color: vec4<f32>,
    shock_color: vec4<f32>,
    cursor_and_shock: vec4<f32>, // xy = cursor_uv, zw = shock_center
    params: vec4<f32>,           // x = time, y = grid_size, z = cursor_active, w = shock_time
};

@group(2) @binding(0) var<uniform> mat: HoloBoardUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let time = mat.params.x;
    let grid_size = mat.params.y;
    let cursor_active = mat.params.z;
    let shock_time = mat.params.w;
    let cursor_uv = mat.cursor_and_shock.xy;
    let shock_center = mat.cursor_and_shock.zw;

    // Deep obsidian mirror-glass base
    var base = vec3<f32>(0.012, 0.016, 0.042);
    let diag_sweep = exp(-pow((uv.x + uv.y - 1.0) * 2.5 - 0.25 * sin(time * 0.45), 2.0)) * 0.04;
    base += vec3<f32>(0.04, 0.11, 0.22) * diag_sweep;

    // Crisp cell grid lines
    let g = uv * grid_size;
    let cell_frac = fract(g);
    let d_edge = min(cell_frac, vec2<f32>(1.0) - cell_frac);
    let line_dist = min(d_edge.x, d_edge.y);

    let sharp_line = 1.0 - smoothstep(0.008, 0.024, line_dist);
    let glow_line = exp(-line_dist * 22.0) * 0.16;

    // Tactical micro-grid revealed near cursor
    let sub_g = fract(g * 4.0);
    let sub_d = min(sub_g, vec2<f32>(1.0) - sub_g);
    let sub_line = 1.0 - smoothstep(0.0, 0.04, min(sub_d.x, sub_d.y));

    // Outer neon perimeter border
    let border_d = min(uv, vec2<f32>(1.0) - uv);
    let min_border = min(border_d.x, border_d.y);
    let outer_line = 1.0 - smoothstep(0.004, 0.012, min_border);
    let outer_glow = exp(-min_border * 42.0) * 0.42;

    // Corner intersection pins
    let corner_dist = length(d_edge);
    let node_dot = 1.0 - smoothstep(0.028, 0.062, corner_dist);

    // Proximity cursor ripple glow
    let cur_dist = length(uv - cursor_uv);
    let cur_glow = exp(-cur_dist * 8.0) * cursor_active;
    let cur_ring = exp(-abs(cur_dist - (0.055 + 0.015 * sin(time * 8.0))) * 50.0) * cursor_active;

    // Placement / Smash shockwave ring
    let shock_r = shock_time * 0.9;
    let shock_dist = abs(length(uv - shock_center) - shock_r);
    let shock_fade = exp(-shock_time * 2.8);
    let shock_wave = exp(-shock_dist * 30.0) * shock_fade;

    let center_dist = length(uv - vec2<f32>(0.5, 0.5));
    let breathe = 0.85 + 0.15 * sin(time * 1.8 - center_dist * 6.0);

    let grid_col = mix(
        mat.grid_color.rgb,
        mat.accent_color.rgb,
        0.22 + 0.18 * sin(uv.x * 3.14159 + time * 0.5)
    );

    var col = base;
    col += grid_col * sub_line * (0.025 + 0.26 * cur_glow);
    col += grid_col * (sharp_line * 0.62 + glow_line * breathe);
    col += mix(grid_col, vec3<f32>(0.8, 0.96, 1.0), 0.45) * node_dot * 0.42;
    col += mix(mat.grid_color.rgb, vec3<f32>(1.0), 0.25) * (outer_line * 0.92 + outer_glow * 0.45);
    col += mat.grid_color.rgb * (cur_glow * 0.42 + cur_ring * 0.78);
    col += mat.shock_color.rgb * shock_wave * 1.55;

    return vec4<f32>(col, 1.0);
}
