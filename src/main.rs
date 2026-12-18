mod state;
mod colormap;

use std::sync::Arc;

use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::EventLoop, window::Window};

use crate::state::*;

#[derive(Default)]
struct App {
    state: Option<State>
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window_attribs = Window::default_attributes().with_title("WGPU template");

        let window = Arc::new(
            event_loop.create_window(window_attribs).unwrap()
        );

        self.state = Some(pollster::block_on(State::new(window.clone())));
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let Some(gpustate) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                gpustate.update();

                let err = gpustate.render();
                match err {
                    Ok(_) => {},
                    Err(_) => event_loop.exit(),
                }
            },
            WindowEvent::Resized(size) => {
                gpustate.resize(size.width, size.height);
            },
            WindowEvent::MouseInput { 
                state, 
                button,
                ..
            } => {
                gpustate.mouse_event(state, button);
            },
            WindowEvent::CursorMoved { 
                position,
                ..
            } => {
                gpustate.mouse_moved(position.x, position.y);
            },
            WindowEvent::MouseWheel { 
                delta,
                .. 
            } => {
                match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, dy) => gpustate.mouse_wheel(dy),
                    winit::event::MouseScrollDelta::PixelDelta(p) => {
                        gpustate.mouse_wheel(p.y as f32);
                    },
                }
            },
            WindowEvent::KeyboardInput { 
                event, 
                ..
            } => {
                match event.physical_key {
                    winit::keyboard::PhysicalKey::Code(key_code) => gpustate.key_event(key_code, event.state),
                    _ => {},
                }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();

    let mut app = App::default();
    
    event_loop.run_app(&mut app).unwrap();

}
