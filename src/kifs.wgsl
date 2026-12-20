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
    t: f32,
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

fn hsv_to_rgb(hsv: vec3f) -> vec3f {
    var c = hsv.y * hsv.z;
    var h_prime = 6. * hsv.x;
    var x = c * (1 - abs(h_prime % 2 - 1));
    var rgb1: vec3f;
    if h_prime < 1 {
        rgb1 = vec3f(c, x, 0);
    } else if h_prime < 2 {
        rgb1 = vec3f(x, c, 0);
    } else if h_prime < 3 {
        rgb1 = vec3f(0, c, x);
    } else if h_prime < 4 {
        rgb1 = vec3f(0, x, c);
    } else if h_prime < 5 {
        rgb1 = vec3f(x, 0, c);
    } else {
        rgb1 = vec3f(c, 0, x);
    }

    var m = hsv.z - c;
    return vec3f(rgb1.r + m, rgb1.g + m, rgb1.b + m);
}

fn sky(ray: vec3f) -> vec4f {
    var theta = clamp(1.0 - acos(ray.y) / 3.14159, 0.0, 1.0);
    var h = 0.52;
    var v = smoothstep(0.4, 0.7, theta) * 0.9 + 0.05;
    var s = smoothstep(0.4, 0.6, theta) * 0.7;
    var rgb = hsv_to_rgb(vec3f(h, s, v));
    return vec4f(rgb, 1.0);
}

fn get_camera_ray(x: f32, y: f32, f: f32) -> vec3<f32> {
    var xs = 2 * x / (screen.height) - screen.width / screen.height;
    var ys = -2 * y / screen.height + 1;

    var p = vec3<f32>(xs, ys, 0.0);
    var ray = p - vec3<f32>(0.0, 0.0, f);

    return normalize(ray);
}

fn rodriguez(normal: vec3f, v: vec3f, theta: f32) -> vec3f {
    return v * cos(theta) + cross(normal,v)*sin(theta) + normal * dot(normal, v)*(1 - cos(theta));
}

fn fold(n: vec3f, v: vec3f) -> vec3f {
    if dot(n,v) < 0 {
        return v - 2*dot(n,v)*n;
    } else {
        return v;
    }
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    var r = exp2(-a / k) + exp2(-b / k);
    return -k * log2(r);
}

fn octahedron(point: vec3f, s: f32) -> f32 {
    var p = abs(point);
    var m = p.x+p.y+p.z-s;
    var q: vec3f;
    if (3.0*p.x < m) {
        q = p.xyz;
    } else if (3.0*p.y < m) {
        q = p.yzx;
    } else if (3.0*p.z < m) {
        q = p.zxy;
    } else {
        return m*0.57735027;
    }

    var k = clamp(0.5*(q.z-q.y+s),0.0,s);
    return length(vec3f(q.x,q.y-s+k,q.z-k));

}

fn kifs(point: vec3f) -> f32 {
    var p = point;

    var maxiters = 6;

    var scale = 1.0;

    var dist = octahedron(p, 1.0) - 0.05;

    var n_rot = normalize(vec3f(1,1,1.5));
    var n_fold = normalize(vec3f(1,1,-1));

    for (var i = 0; i < maxiters; i++) {
        p = abs(p);
        p = rodriguez(n_rot, p, glob.t*0.08);
        p = fold(n_fold, p);
        p = p - normalize(vec3f(1,1,1))*1.5;
        p = p * 2.5;
        scale = scale * 2.5;
        var sdf = octahedron(p, 1.0) - 0.05;
        dist = min(dist, sdf/scale);
    }

    return dist;
}

fn sdf(p: vec3f) -> f32 {
    return kifs(p);
}

fn normal_numeric(p: vec3f) -> vec3f {
    //interpolation simplex shape
    const v1: vec3f = vec3f(1, -1, -1);
    const v2: vec3f = vec3f(-1, -1, 1);
    const v3: vec3f = vec3f(-1, 1, -1);
    const v4: vec3f = vec3f(1, 1, 1);

    const h: f32 = 0.00001;

    //function values on scaled and shifted simplex
    var u1 = sdf(p + h * v1);
    var u2 = sdf(p + h * v2);
    var u3 = sdf(p + h * v3);
    var u4 = sdf(p + h * v4);

    //gradient of the lagrange interpolation on the simplex
    return normalize(u1 * v1 + u2 * v2 + u3 * v3 + u4 * v4);
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    var rcos = cos(-mouse_pos.x * 12.);
    var rsin = sin(-mouse_pos.x * 12.);

    var rot_y = mat3x3f(
            vec3f(rcos, 0.0, -rsin),
            vec3f(0.0, 1.0, 0.0),
            vec3f(rsin, 0.0, rcos),
        );

    var vertc = cos((0.5 - mouse_pos.y) * 3.);
    var verts = sin((0.5 - mouse_pos.y) * 3.);

    var rot_x = mat3x3f(
            vec3f(1.0, 0.0, 0.0),
            vec3f(0.0, vertc, -verts),
            vec3f(0.0, verts, vertc),
        );

    var p = vec3f(0.0, 0.0, 2.5);
    var ray = get_camera_ray(pos.x, pos.y, 1.5);

    p = rot_y * rot_x * p;
    ray = rot_y * rot_x * ray;

    var sun = normalize(-vec3f(0.5, -1, -0.2));

    var totaldist = 0.0;
    var iters = 0;
    var cutoff = 100.;

    var maxit = 80;

    var color = vec4f(0, 0, 0, 0);

    for(var i = 0; i < maxit; i++) {
        var pt = p;

        var dist = sdf(pt);

        if dist < 0.0001 {
            //color = sky(reflect(ray, normal(p)));
            //lambert shading + ambient 0.05
            //var normal = normal(pt);
            var normal = normal_numeric(pt);
            var lambert = clamp(dot(normal, sun), 0.0, 1.0);
            var refl = reflect(ray, normal);
            var specular = pow(max(dot(refl, sun), 0.0), 10.);
            var diffuse = clamp(lambert, 0.02, 1.0);
            color = 0.8 * diffuse * vec4f(1.0, 1.0, 1.0, 1.0) + 0.3 * specular * vec4f(1, 1, 1, 1);
            break;
        }

        if totaldist > cutoff {
            color = sky(ray);
            break;
        }

        totaldist += dist;

        p = p + dist * ray;
        iters++;
    }

    //var c = f32(iters - 10) /  f32(maxit);
    //return vec4f(c, c, c, 1.0);

    var c = f32(iters) / (f32(maxit));

    return vec4<f32>(colormap(c), 1.0);
    //return color;
}
