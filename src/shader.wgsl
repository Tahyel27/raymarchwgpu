struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    //@location(0) tex_coord: vec2<f32> 
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VertexOutput {
    var vertices= array<vec3<f32>, 4>(
        vec3<f32>(1.0, 1.0, 0.0),
        vec3<f32>(-1.0, 1.0, 0.0),
        vec3<f32>(-1.0, -1.0, 0.0),
        vec3<f32>(1.0,-1.0,0.0)
    );
    
    var out: VertexOutput;

    out.position = vec4<f32>(vertices[vi], 1.0);

    return out;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.5, 0.8, 0.0);
} 