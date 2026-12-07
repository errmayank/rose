struct Globals {
    viewport_size: vec2<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;

struct QuadInstance {
    @location(0) origin: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) background: vec4<f32>,
}

struct QuadVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) background: vec4<f32>,
}

@vertex
fn vs_quad(@builtin(vertex_index) vertex_index: u32, quad: QuadInstance) -> QuadVarying {
    let corner = vec2<f32>(f32(vertex_index & 1u), f32(vertex_index >> 1u));
    let position = quad.origin + corner * quad.size;
    let clip_position = position / globals.viewport_size * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);

    var output: QuadVarying;
    output.position = vec4<f32>(clip_position, 0.0, 1.0);
    output.background = quad.background;
    return output;
}

@fragment
fn fs_quad(input: QuadVarying) -> @location(0) vec4<f32> {
    return input.background;
}
