struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    //@location(0) tex_coord: vec2<f32> 
}

struct Screen {
    height: f32,
    width: f32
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

@group(0) @binding(0) var<uniform> screen: Screen;  

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {

    var x = 2 * (screen.height / (screen.width * screen.width)) * pos.x - screen.height / screen.width;
    var y = -2 * pos.y / screen.height + 1; 

    return vec4<f32>(x + 1.0, y + 1.0, 0.8, 1.0);
} 