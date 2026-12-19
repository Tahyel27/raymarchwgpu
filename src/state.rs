use std::sync::Arc;

use wgpu::{ documentation::best_practices, util::DeviceExt};
use winit::{event::{ElementState, MouseButton}, keyboard::KeyCode::{self, KeyF}, window::{Fullscreen, Window}};

use crate::colormap::{Colormap, ColormapUnfirom};

#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ScreenUniform {
    height: f32,
    width: f32
}

#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MousePosition {
    x: f32,
    y: f32
}

#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct GlobalData {
    t: f32
}

pub struct State{
    window: Arc<Window>,
    is_configured: bool,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,

    render_pipeline: wgpu::RenderPipeline,
    index_buffer: wgpu::Buffer,
    bg: wgpu::BindGroup,
    screen: ScreenUniform,
    screen_buffer: wgpu::Buffer,
    colormap_buffer: wgpu::Buffer,
    mouse_position: MousePosition,
    mouse_buffer: wgpu::Buffer,
    global_buffer: wgpu::Buffer,

    start_time: std::time::Instant
}

impl State {
    pub async fn new(window: Arc<Window>) -> Self {
        //<boilerplate>
        let size = window.inner_size();

        let instance = wgpu::Instance::default();

        let surface = instance.create_surface(window.clone()).unwrap();

        let is_configured = true;

        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: Default::default(),
            compatible_surface: Some(&surface),
            apply_limit_buckets: Default::default(),
        })
            .await
            .unwrap();

        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor::default())
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);

        let surface_format = surface_caps.formats.iter()
            .find(|f| f.has_srgb_suffix())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration{
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0], //VSync can be set here
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        surface.configure(&device, &config);

        //</boilerplate>

        let indices: [u16; 6] = [0, 1, 3, 1, 2, 3];
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label:  Some("index buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });

        let screen = ScreenUniform{ height: config.height as f32, width: config.width as f32};
        let screen_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label: Some("screen buffer"),
            contents: bytemuck::cast_slice(&[screen]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST
        });
        let colormap_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label: Some("colormap buffer"),
            contents: bytemuck::cast_slice(&[ColormapUnfirom::from_colormap(&Colormap::palette_purple_orange())]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let mouse_position = MousePosition::default();

        let mouse_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label: Some("mouse position"),
            contents: bytemuck::cast_slice(&[mouse_position]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let global_data = GlobalData::default();

        let global_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label: Some("global data"),
            contents: bytemuck::cast_slice(&[global_data]),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
        });

        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{
            label: Some("bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry{
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { 
                        ty: wgpu::BufferBindingType::Uniform, 
                        has_dynamic_offset: false, 
                        min_binding_size: None 
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry{
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { 
                        ty: wgpu::BufferBindingType::Uniform, 
                        has_dynamic_offset: false, 
                        min_binding_size: None 
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry{
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { 
                        ty: wgpu::BufferBindingType::Uniform, 
                        has_dynamic_offset: false, 
                        min_binding_size: None 
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry{
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { 
                        ty: wgpu::BufferBindingType::Uniform, 
                        has_dynamic_offset: false, 
                        min_binding_size: None 
                    },
                    count: None,
                }
            ] 
        });

        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor{
            label: Some("bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry{
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(screen_buffer.as_entire_buffer_binding()),
                },
                wgpu::BindGroupEntry{
                    binding: 1,
                    resource: wgpu::BindingResource::Buffer(colormap_buffer.as_entire_buffer_binding())
                },
                wgpu::BindGroupEntry{
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(mouse_buffer.as_entire_buffer_binding())
                },
                wgpu::BindGroupEntry{
                    binding: 3,
                    resource: wgpu::BindingResource::Buffer(global_buffer.as_entire_buffer_binding())
                }
            ]
        });

        let vertex_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor{
            label: Some("vertex shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("vertex.wgsl").into()),
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor{
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader2.wgsl").into()),
        });

        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{
            label: Some("Render pipeline layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
            label: Some("render pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState{
                module: &vertex_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState{
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState{
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState{
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState{
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::all(),
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let start_time = std::time::Instant::now();

        Self { 
            window,
            is_configured,
            surface,
            device,
            queue,
            config,

            render_pipeline,
            index_buffer,
            bg,
            screen,
            screen_buffer,
            colormap_buffer,
            mouse_position,
            mouse_buffer,
            global_buffer,

            start_time
        }
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        //<boilerplate> 
        self.window.request_redraw();

        if !self.is_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout => return Ok(()),
            wgpu::CurrentSurfaceTexture::Occluded => return Ok(()),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            },
            wgpu::CurrentSurfaceTexture::Lost => anyhow::bail!("Device lost!"),
            wgpu::CurrentSurfaceTexture::Validation => return Ok(()),
        };

        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Background Pass"),
                //where we are going to draw the colors
                color_attachments: &[Some(wgpu::RenderPassColorAttachment{
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    //what are we going to do with the colors
                    ops: wgpu::Operations{
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.001, g: 0.005, b: 0.02, a: 1.0 }),
                        store: wgpu::StoreOp::Store
                    },
                })],
                //will be need later
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.bg, &[]);
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..6, 0, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        Ok(())
    }

    pub fn update(&mut self) {
        self.queue.write_buffer(&self.mouse_buffer, 0, bytemuck::cast_slice(&[self.mouse_position]));
        let t = self.start_time.elapsed().as_secs_f32();
        let glob_data = GlobalData {
            t,
        };
        self.queue.write_buffer(&self.global_buffer, 0, bytemuck::cast_slice(&[glob_data]));
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.height = height;
            self.config.width = width;
            self.surface.configure(&self.device, &self.config);

            //update the camera if used
            self.screen.height = height as f32;
            self.screen.width = width as f32;
            self.queue.write_buffer(&self.screen_buffer, 0, bytemuck::cast_slice(&[self.screen]));
        }
        self.window.request_redraw();
    }

    pub fn mouse_moved(&mut self, x: f64, y: f64) {
        self.mouse_position.x = x as f32 / self.config.width as f32;
        self.mouse_position.y = y as f32 / self.config.height as f32;
    }

    pub fn mouse_press_event(&mut self, _button: MouseButton) {
        //mouse press event
    }

    pub fn mouse_event(&mut self, state: ElementState, button: MouseButton) {
        match button {
            MouseButton::Left => {
                match state {
                    ElementState::Pressed => {
                        //left mouse press
                    },
                    ElementState::Released => {
                        //right mouse press
                    }
                }
            },
            _ => {}
        }
    }

    pub fn mouse_wheel(&mut self, delta: f32) {
        //mouse wheel event
    }

    pub fn key_event(&mut self, key_code: KeyCode, state: ElementState) {
        if key_code == KeyF && state.is_pressed() {
            match self.window.fullscreen() {
                Some(_) => {
                    self.window.set_fullscreen(None);
                },
                None => {
                    self.window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                },
            }
        }
    }

}