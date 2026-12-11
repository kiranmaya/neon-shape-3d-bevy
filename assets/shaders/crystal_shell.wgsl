#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct CrystalUniforms {
    color: vec4<f32>,
    core_color: vec4<f32>,
    light_dir_time: vec4<f32>,      // xyz = light_dir, w = time
    laser_pos_intensity: vec4<f32>, // xyz = laser_pos, w = laser_intensity
    laser_color: vec4<f32>,         // rgb = laser_color, a = unused
    fx_params: vec4<f32>,           // x = slam_flash, y = hover, z = smash_target, w = unused
};

@group(2) @binding(0) var<uniform> mat: CrystalUniforms;

fn caustic_pattern(p: vec3<f32>, t: f32) -> f32 {
    let q = p * 6.2;
    let a = sin(q.x + sin(q.z * 1.4 + t * 1.5)) * cos(q.y * 1.7 - t * 1.1);
    let b = sin(q.z * 1.3 - cos(q.x * 1.5 - t * 1.2)) * cos(q.x * 1.1 + t * 0.9);
    let c = 1.0 - clamp(abs(a + b) * 0.65, 0.0, 1.0);
    let c2 = c * c;
    return c2 * c2;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = mat.light_dir_time.w;
    let base_col = mat.color.rgb;
    let core_col = mat.core_color.rgb;
    let slam_flash = mat.fx_params.x;
    let hover = mat.fx_params.y;
    let smash_target = mat.fx_params.z;

    let n = normalize(in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    let l = normalize(mat.light_dir_time.xyz);
    let h = normalize(l + v);

    let ndotv = max(dot(n, v), 0.0);
    let fres1 = 1.0 - ndotv;
    let fres2 = fres1 * fres1;
    let fresnel = fres2 * sqrt(fres1);
    let sharp_fresnel = fres2 * fres2 * fres1;

    // Local pseudo-space from UV & world height for crystal caustics
    let local_p = vec3<f32>(in.uv.x - 0.5, in.world_position.y, in.uv.y - 0.5);

    // Single-pass caustic with chromatic RGB dispersion tint
    let refr = refract(-v, n, 1.0 / 1.49);
    let c_main = caustic_pattern(local_p + refr * 0.26, time);
    let chroma = vec3<f32>(
        c_main * (0.85 + 0.15 * sin(local_p.x * 9.0 + time)),
        c_main,
        c_main * (0.85 + 0.15 * cos(local_p.z * 9.0 - time))
    );
    let dispersion = chroma * mix(base_col, core_col, 0.35);

    // Crisp bevel ridge highlights
    let edge_dist = abs(in.uv - vec2<f32>(0.5, 0.5));
    let bevel_ridge = smoothstep(0.32, 0.46, max(edge_dist.x, edge_dist.y));
    let top_crown = smoothstep(0.30, 0.48, in.world_position.y);
    let facet_edge = clamp(bevel_ridge * 0.65 + top_crown * 0.45 * bevel_ridge, 0.0, 1.0);

    // Saturated deep crystal core glow
    let core_dist = length(vec3<f32>(local_p.x, (local_p.y - 0.23) * 1.4, local_p.z));
    let inner_glow = exp(-core_dist * 3.4) * (0.85 + 0.15 * sin(time * 2.6 + in.world_position.x * 1.4));

    // Fast repeated-squaring crystal speculars (avoids pow(x, 110))
    let ndoth = max(dot(n, h), 0.0);
    let s2 = ndoth * ndoth;
    let s4 = s2 * s2;
    let s16 = (s4 * s4) * (s4 * s4);
    let s64 = (s16 * s16) * (s16 * s16);
    let spec_sharp = s64 * s16 * 1.45;
    let spec_broad = s16 * s4 * 0.24;

    let l2 = normalize(vec3<f32>(-0.65, 0.45, -0.65));
    let ndoth2 = max(dot(n, normalize(l2 + v)), 0.0);
    let r2 = ndoth2 * ndoth2;
    let r8 = (r2 * r2) * (r2 * r2);
    let spec2 = (r8 * r8 * r8 * r8) * 0.55;

    // Warm golden GI bounce from nearby plasma laser walls
    let to_laser = mat.laser_pos_intensity.xyz - in.world_position.xyz;
    let laser_dist_sq = dot(to_laser, to_laser);
    let laser_atten = mat.laser_pos_intensity.w / (1.0 + laser_dist_sq * 1.6);
    let laser_diff = max(dot(n, normalize(to_laser)), 0.12);
    let laser_bounce = mat.laser_color.rgb * laser_atten * laser_diff * 0.72;

    // Rich saturated body
    let diff = 0.22 + 0.58 * max(dot(n, l), 0.0);
    var col = base_col * base_col * 0.55 + base_col * diff * 0.52;
    col += base_col * inner_glow * 0.68;
    col += dispersion * 0.44;
    col += base_col * fresnel * 1.05;
    col += core_col * sharp_fresnel * 0.55;
    col += mix(base_col, core_col, 0.55) * facet_edge * 0.48;
    col += vec3<f32>(1.0) * spec_sharp + core_col * spec_broad + base_col * spec2 * 0.8;
    col += laser_bounce;

    // Slam-in placement energy flash
    col += core_col * slam_flash * 1.3;
    if (smash_target > 0.01) {
        let pulse = 0.5 + 0.5 * sin(time * 14.0);
        col = mix(col, vec3<f32>(1.0, 0.18, 0.35) * 1.6, smash_target * (0.35 + 0.35 * pulse));
    } else if (hover > 0.01) {
        col += core_col * hover * 0.28;
    }

    let alpha = clamp(0.76 + fresnel * 0.20 + facet_edge * 0.12 + slam_flash * 0.18, 0.76, 0.96);
    return vec4<f32>(col, alpha);
}
