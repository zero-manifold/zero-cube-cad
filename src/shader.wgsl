struct Uniforms {
    view_proj: mat4x4<f32>,
    eye_pos: vec4<f32>,
    ghost_color: vec4<f32>,
    base_color: vec4<f32>,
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

@fragment
fn fs_mesh(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let key_dir = normalize(vec3<f32>(0.55, 0.35, 0.75));
    let fill_dir = normalize(vec3<f32>(-0.6, -0.4, 0.25));
    let key = max(dot(n, key_dir), 0.0) * 0.65;
    let fill = max(dot(n, fill_dir), 0.0) * 0.25;
    let ambient = 0.24;

    let base_color = uniforms.base_color.rgb;
    let spec_strength = uniforms.base_color.a;
    let view_dir = normalize(uniforms.eye_pos.xyz - in.world_pos);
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
