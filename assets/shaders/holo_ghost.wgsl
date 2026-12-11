#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct HoloGhostUniforms {
    color: vec4<f32>,
    params: vec4<f32>, // x = time, y = opacity
};

@group(2) @binding(0) var<uniform> mat: HoloGhostUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.params.x;
    let opacity = mat.params.y;

    let n = normalize(in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    let fresnel = pow(1.0 - max(dot(n, v), 0.0), 2.0);
    let scanline = 0.78 + 0.22 * sin(in.world_position.y * 42.0 - time * 10.0);
    let pulse = 0.80 + 0.20 * sin(time * 5.0);
    let col = mat.color.rgb * (0.42 + fresnel * 1.35) * scanline * pulse;
    let alpha = clamp((0.24 + fresnel * 0.74) * opacity, 0.0, 0.92);
    return vec4<f32>(col, alpha);
}
