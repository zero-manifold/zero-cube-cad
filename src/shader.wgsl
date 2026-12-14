struct Uniforms {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    ghost_color: vec4<f32>,
    base_color: vec4<f32>,
    // [pbr_active (0/1), metallic, roughness, exposure]
    render_params: vec4<f32>,
    // [env_r, env_g, env_b, rim_strength]
    env_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct MeshIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct MeshOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

@vertex
fn vs_mesh(in: MeshIn) -> MeshOut {
    var out: MeshOut;
    out.clip_pos = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.world_pos = in.pos;
    out.normal = in.normal;
    return out;
}

fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_mesh(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let key_dir = normalize(vec3<f32>(0.55, 0.35, 0.75));
    let fill_dir = normalize(vec3<f32>(-0.6, -0.4, 0.25));
    let view_dir = normalize(uniforms.eye_pos.xyz - in.world_pos);
    let base_color = uniforms.base_color.rgb;

    if uniforms.render_params.x > 0.5 {
        let metallic = clamp(uniforms.render_params.y, 0.0, 1.0);
        let rough = clamp(uniforms.render_params.z, 0.05, 1.0);
        let exposure = max(uniforms.render_params.w, 0.1);
        let rim_strength = uniforms.env_color.w;
        let env_rgb = uniforms.env_color.rgb;

        let half_key = normalize(key_dir + view_dir);
        let n_dot_l = max(dot(n, key_dir), 0.0);
        let n_dot_v = max(dot(n, view_dir), 0.001);
        let n_dot_h = max(dot(n, half_key), 0.0);

        let f0 = mix(vec3<f32>(0.04), base_color, metallic);
        let fresnel = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - max(dot(half_key, view_dir), 0.0), 5.0);
        let alpha = rough * rough;
        let alpha2 = alpha * alpha;
        let denom = (n_dot_h * n_dot_h) * (alpha2 - 1.0) + 1.0;
        let ggx = alpha2 / max(3.14159265 * denom * denom, 0.0001);

        let diffuse = base_color * (1.0 - metallic) * (n_dot_l * 0.85 + max(dot(n, fill_dir), 0.0) * 0.28);
        let spec_brdf = fresnel * ggx * 0.35;
        let hemi = mix(vec3<f32>(0.10, 0.12, 0.15), env_rgb * 0.42, n.z * 0.5 + 0.5);
        let rim = pow(1.0 - n_dot_v, 3.0) * rim_strength * env_rgb;

        let hdr = (diffuse + spec_brdf * n_dot_l + hemi * base_color + rim) * exposure;
        return vec4<f32>(aces_tonemap(hdr), 1.0);
    }

    let key = max(dot(n, key_dir), 0.0) * 0.65;
    let fill = max(dot(n, fill_dir), 0.0) * 0.25;
    let ambient = 0.24;
    let spec_strength = uniforms.base_color.a;
    let half_vec = normalize(key_dir + view_dir);
    let spec = pow(max(dot(n, half_vec), 0.0), 32.0) * spec_strength;
    let lit = base_color * (ambient + key + fill) + vec3<f32>(spec);
    return vec4<f32>(lit, 1.0);
}

@fragment
fn fs_ghost(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let key_dir = normalize(vec3<f32>(0.55, 0.35, 0.75));
    let key = max(abs(dot(n, key_dir)), 0.25) * 0.75 + 0.25;
    return vec4<f32>(uniforms.ghost_color.rgb * key, uniforms.ghost_color.a);
}

struct LineIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct LineOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_line(in: LineIn) -> LineOut {
    var out: LineOut;
    out.clip_pos = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_line(in: LineOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
