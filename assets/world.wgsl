struct Light {
    position: vec3<f32>,
    radius: f32,
    colour: vec3<f32>,
    brightness: f32,
}

struct UniformData {
    matrices: array<mat4x4<f32>, 2>,
    model: mat4x4<f32>,
    uv_scale: vec4<f32>,
    colour_shift: vec4<f32>,
    light_count: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
    lights: array<Light, 64>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) colour_shift: vec3<f32>,
    @location(3) world_position: vec3<f32>,
    @location(4) opacity: f32,
}

@group(0) @binding(0) var<uniform> u_data: UniformData;
@group(1) @binding(0) var t_diffuse: texture_2d<f32>;
@group(1) @binding(1) var s_diffuse: sampler;

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @builtin(view_index) view_index: u32,
) -> VertexOutput {
    let matrix = u_data.matrices[view_index];
    let world_position = u_data.model * vec4<f32>(position, 1.0);

    var output: VertexOutput;
    output.position = matrix * world_position;
    output.world_position = world_position.xyz;
    output.normal = normalize((u_data.model * vec4<f32>(normal, 0.0)).xyz);
    output.uv = uv * u_data.uv_scale.xy;
    output.colour_shift = u_data.colour_shift.xyz;
    output.opacity = u_data.colour_shift.w;
    return output;
}

// Fades smoothly to 0 at the light's radius
fn attenuation(dist: f32, radius: f32) -> f32 {
    let r = dist / radius;
    let w = saturate(1.0 - r * r * r * r);
    return (w * w) / max(dist * dist, 0.0001);
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(input.normal);
    let tex = textureSample(t_diffuse, s_diffuse, input.uv);
    let base_color = tex.rgb * input.colour_shift;
    let alpha = tex.a * input.opacity;

    // Skip nearly invisible pixels
    if (alpha < 0.01) { discard; }

    // Ambient + existing sun
    let sun_direction = normalize(vec3<f32>(1.0, 1.0, 1.0));
    let sun = max(dot(normal, sun_direction), 0.0) * 0.8;
    var lighting = vec3<f32>(0.2 + sun);

    // Point lights
    for (var i = 0u; i < u_data.light_count; i++) {
        let light = u_data.lights[i];

        let to_light = light.position - input.world_position;
        let dist = length(to_light);
        if (dist > light.radius) { continue; }

        let light_direction = to_light / dist;
        let diffuse = max(dot(normal, light_direction), 0.0);

        lighting += light.colour * light.brightness * diffuse * attenuation(dist, light.radius);
    }

    return vec4<f32>(base_color * lighting, 1.0);
}
