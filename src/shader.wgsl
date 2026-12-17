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

fn get_ray(x: f32, y: f32) -> vec3<f32> {
    var p = vec3<f32>(x, y, 0.0);
    var ray = p - vec3<f32>(0.0, 0.0, 1.0);
    return normalize(ray);
}

fn sdf(p: vec3<f32>) -> f32 {
    return length(p);
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {

    var x = 2 * pos.x / (screen.height) -  screen.width / screen.height;
    var y = -2 * pos.y / screen.height + 1; 

    var maxit = 80;

    var p = vec3<f32>(0,0,1);
    var ray = get_ray(x, y);
    var iters = 0;
    var c: f32;

    for (var i = 0; i < maxit; i++) {
        if sdf(p) < 0.4 {
            c = p.z;
            break;
        }
        p = p + 0.01 * ray;
    }

    //c = f32(iters) / f32(maxit);

    return vec4<f32>(c, c, c, 1.0);
} 