//implements the colormap from: https://iquilezles.org/articles/palettes/
pub struct Colormap {
    a: wgpu::Color,
    b: wgpu::Color,
    c: wgpu::Color,
    d: wgpu::Color
}

#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ColormapUnfirom {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    d: [f32; 4],
}

impl Colormap {
    pub fn palette_purple_orange() -> Self {
        Self {
            a: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            b: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            c: wgpu::Color{ r: 1.0, g: 0.7, b: 0.4, a: 1.0 },
            d: wgpu::Color{ r: 0.0, g: 0.15, b: 0.2, a: 1.0 },
        }
    }

    pub fn rainbow() -> Self {
        Self {
            a: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            b: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            c: wgpu::Color{ r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            d: wgpu::Color{ r: 0.0, g: 0.33, b: 0.67, a: 1.0 },
        }
    }

    pub fn purple_yellow() -> Self {
        Self {
            a: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            b: wgpu::Color{ r: 0.5, g: 0.5, b: 0.5, a: 1.0 },
            c: wgpu::Color{ r: 2.0, g: 1.0, b: 0.0, a: 1.0 },
            d: wgpu::Color{ r: 0.5, g: 0.2, b: 0.25, a: 1.0 },
        }
    }

    pub fn red_green() -> Self {
        Self { 
            a: wgpu::Color{ r: 0.8, g: 0.5, b: 0.4, a: 1.0 },
            b: wgpu::Color{ r: 0.2, g: 0.4, b: 0.2, a: 1.0 },
            c: wgpu::Color{ r: 2.0, g: 1.0, b: 1.0, a: 1.0 },
            d: wgpu::Color{ r: 0.5, g: 0.2, b: 0.25, a: 1.0 },
        }
    }
}

impl ColormapUnfirom {
    pub fn from_colormap(colormap: &Colormap) -> Self {
        Self {
            a: [colormap.a.r as f32, colormap.a.g as f32, colormap.a.b as f32, colormap.a.a as f32],
            b: [colormap.b.r as f32, colormap.b.g as f32, colormap.b.b as f32, colormap.b.a as f32],
            c: [colormap.c.r as f32, colormap.c.g as f32, colormap.c.b as f32, colormap.c.a as f32],
            d: [colormap.d.r as f32, colormap.d.g as f32, colormap.d.b as f32, colormap.d.a as f32],
        }
    }
}