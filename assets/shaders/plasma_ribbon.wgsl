#import bevy_pbr::forward_io::VertexOutput

struct PlasmaRibbonUniforms {
    color: vec4<f32>,
    params: vec4<f32>, // x = time, y = valid (0..1), z = unused, w = unused
};

@group(2) @binding(0) var<uniform> mat: PlasmaRibbonUniforms;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.params.x;
    let valid = mat.params.y;
    let uv = in.uv;

    let dist_center = abs(uv.y - 0.5) * 2.0;
    let flow = 0.65 + 0.35 * sin(uv.x * 18.0 - time * 14.0);
    let wave = 0.5 + 0.5 * sin(uv.x * 32.0 + time * 19.0);
    let core = exp(-dist_center * 5.2);
    let halo = exp(-dist_center * 2.0) * 0.65;
    let tip_fade = smoothstep(0.0, 0.08, uv.x) * smoothstep(1.0, 0.92, uv.x);

    let tint = mix(mat.color.rgb, vec3<f32>(0.25, 1.0, 0.55), valid);
    let col = tint * halo * (0.85 + 0.35 * flow) + vec3<f32>(0.92, 0.99, 1.0) * core * (1.1 + 0.4 * wave);
    let alpha = clamp((core + halo) * tip_fade, 0.0, 1.0);
    return vec4<f32>(col * 1.45, alpha);
}
