#import bevy_pbr::forward_io::VertexOutput

struct CosmicSkyUniforms {
    top_color: vec4<f32>,
    mid_color: vec4<f32>,
    glow_color: vec4<f32>,
    accent_color: vec4<f32>,
    params: vec4<f32>, // x = time
};

@group(2) @binding(0) var<uniform> mat: CosmicSkyUniforms;

fn hash3(p_in: vec3<f32>) -> f32 {
    var p = fract(p_in * 0.3183099 + 0.1);
    p *= 17.0;
    return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

fn noise3(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let f_raw = fract(x);
    let f = f_raw * f_raw * (3.0 - 2.0 * f_raw);
    return mix(
        mix(
            mix(hash3(i + vec3<f32>(0.0, 0.0, 0.0)), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), f.x),
            mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), f.x),
            f.y
        ),
        mix(
            mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), f.x),
            mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), f.x),
            f.y
        ),
        f.z
    );
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.params.x;
    let d = normalize(in.world_position.xyz);
    let h = clamp(d.y * 0.5 + 0.5, 0.0, 1.0);
    var col = mix(mat.mid_color.rgb, mat.top_color.rgb, smoothstep(0.42, 0.92, h));

    // Swirling cosmic nebula clouds (single 3D octave + trig swirl for high mobile FPS)
    let n1 = noise3(d * 3.4 + vec3<f32>(time * 0.015, 0.0, -time * 0.01));
    let swirl = 0.5 + 0.5 * sin(d.x * 5.2 + d.z * 4.4 - time * 0.09);
    let nebula = smoothstep(0.34, 0.80, n1 * 0.72 + swirl * 0.28);
    let neb2 = nebula * nebula;
    col += mat.glow_color.rgb * nebula * 0.85;
    col += mat.accent_color.rgb * (neb2 * nebula) * 0.22;

    // Horizon glow band
    let horizon = exp(-abs(d.y) * 7.5);
    col += mix(mat.glow_color.rgb, mat.accent_color.rgb, 0.32) * horizon * 0.45;

    // Crisp circular sub-pixel pinpoint stars (no expensive trig projection)
    let star_uv = d.xz / (abs(d.y) + 0.42) * 44.0;
    let cell = floor(star_uv);
    let f_cell = fract(star_uv) - 0.5;
    let rnd = hash3(vec3<f32>(cell, 1.37));
    if (rnd > 0.925) {
        let offset = vec2<f32>(fract(rnd * 31.7) - 0.5, fract(rnd * 73.1) - 0.5) * 0.52;
        let dv = f_cell - offset;
        let star = max(0.0, 1.0 - dot(dv, dv) * 58.0);
        let star2 = star * star;
        let twinkle = 0.70 + 0.30 * sin(time * 2.8 + rnd * 200.0);
        col += vec3<f32>(0.82, 0.92, 1.0) * star2 * twinkle * 0.95;
    }

    return vec4<f32>(col, 1.0);
}
