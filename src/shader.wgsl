struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    //@location(0) tex_coord: vec2<f32> 
}

struct Screen {
    height: f32,
    width: f32,
}

struct Colormap {
    a: vec4<f32>,
    b: vec4<f32>,
    c: vec4<f32>,
    d: vec4<f32>,
}

struct GlobalData {
    t: f32
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VertexOutput {
    var vertices = array<vec3<f32>, 4>(
            vec3<f32>(1.0, 1.0, 0.0),
            vec3<f32>(-1.0, 1.0, 0.0),
            vec3<f32>(-1.0, -1.0, 0.0),
            vec3<f32>(1.0, -1.0, 0.0),
        );

    var out: VertexOutput;

    out.position = vec4<f32>(vertices[vi], 1.0);

    return out;
}

@group(0) @binding(0)
var<uniform> screen: Screen;
@group(0) @binding(1)
var<uniform> colormap_data: Colormap;
@group(0) @binding(2)
var<uniform> mouse_pos: vec2<f32>;
@group(0) @binding(3)
var<uniform> glob: GlobalData;  

//INSPO: https://iquilezles.org/articles/palettes/
fn palette(value: f32, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    return a + b * cos(6.283185 * (c * value + d));
}

fn colormap(value: f32) -> vec3<f32> {
    /*var r = max(0.0, min(1.0, 1.5 - abs(4.0 * value - 3.0)));
    var g = max(0.0, min(1.0, 1.5 - abs(4.0 * value - 2.0)));
    var b = max(0.0, min(1.0, 1.5 - abs(4.0 * value - 1.0)));*/

    return palette(
            value,
            colormap_data.a.xyz,
            colormap_data.b.xyz,
            colormap_data.c.xyz,
            colormap_data.d.xyz,
        );
}

//takes in frag coord
fn get_camera_ray(x: f32, y: f32, f: f32) -> vec3<f32> {
    var xs = 2 * x / (screen.height) - screen.width / screen.height;
    var ys = -2 * y / screen.height + 1;

    var p = vec3<f32>(xs, ys, 0.0);
    var ray = p - vec3<f32>(0.0, 0.0, f);

    return normalize(ray);
}

fn get_ray(x: f32, y: f32) -> vec3<f32> {
    var p = vec3<f32>(x, y, 0.0);
    var ray = p - vec3<f32>(0.0, 0.0, 1.0);
    return normalize(ray);
}

fn harmonic_mess(p: vec3<f32>) -> f32 {
    return sin(24. * p.x) + sin(91. * p.y) + sin(61. * p.z) + 0.5*sin(116. * p.x) + 0.3*sin(94. * p.y);
}

fn sdf(p: vec3<f32>) -> f32 {
    var tilty = sin(0.5*glob.t);
    var tiltz = cos(0.5*glob.t);
    return length(p - vec3<f32>(0.5, 0.5, 0.5)) + 0.011 * sin(80 * ((p.x-0.5)*tilty + (p.z-0.5)*tiltz)) - 0.3*(mouse_pos.x) - 0.1;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {

    var maxit = 40;

    //var p = vec3<f32>(1.0 - mouse_pos.x, mouse_pos.y, 2);
    var start_z = 2 - glob.t;
    var p = vec3<f32>(0.3*sin(0.8*glob.t), 0.12 * sin(0.5 * glob.t), start_z);
    var ray = get_camera_ray(pos.x, pos.y, 1.5);
    var total_dist = 0.0;
    var iters = 0;
    var c: f32;

    for(var i = 0; i < maxit; i++) {
        //var pt = vec3<f32>(p.x, p.y, modf(p.z).fract);
        var tang_xy = vec2f(p.y,p.x);
        var r_xy = length(p.xy);
        var phi = atan2(p.x, p.y);
        var phi_t = phi + (mouse_pos.y - 0.5)*0.5*(p.z - start_z);
        var pt = vec3<f32>(r_xy*cos(phi_t), r_xy*sin(phi_t), p.z);
        //var shift_x = -0.2 * (mouse_pos.y - 0.5) * sin(0.35 * p.z) * r_xy;
        //var shift_y = 0.2 * (mouse_pos.y - 0.5) * cos(0.35 * p.z) * r_xy;
        //var shift_x = -0.2 * (mouse_pos.y - 0.5) * tang_xy.x * r_xy;
        //var shift_y = 0.2 * (mouse_pos.y - 0.5) * tang_xy.y * r_xy;
        //var pt = vec3<f32>(p.x + shift_x, p.y + shift_y, p.z);
        pt = fract(pt);
        var dist = sdf(pt);

        if dist <= 0.001 {
            break;
        }

        /*if length(p) > 100. {
            break;
        }*/
        iters += 1;
        p = p + dist * ray;
        total_dist += dist;
        //p = modf(p).fract;
    }

    //c = modf(p.z).fract + 1.0 - total_dist * 0.05;

    c = f32(iters) / (2. * f32(maxit)) + total_dist * 0.05;

    //return vec4<f32>(c, c, c, 1.0);
    return vec4<f32>(colormap(c), 1.0);
}
