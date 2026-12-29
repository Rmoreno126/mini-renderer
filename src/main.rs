use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};
mod gpu;

#[derive(Default)]
struct App {
    window: Option<Arc<Window>>, // None until winit says we can create it
    gpu: Option<gpu::Gpu>,       // None until we have a window and can initialize the GPU
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // create the window and store it in self.window
        /*
        when winit says we can create a window:
            settings = default window settings, with my title
            window   = ask the event loop to create a window from settings
                       (if that fails, stop and show the error)
            shared   = wrap window so other code can share it
            save shared in this app's window field
        */
        let settings = Window::default_attributes().with_title("Mini Renderer");
        match event_loop.create_window(settings) {
            Ok(window) => {
                let shared = Arc::new(window);
                self.window = Some(shared);
            }
            Err(err) => {
                eprintln!("Failed to create window: {:?}", err);
                event_loop.exit();
            }
        };

        // Initialize the GPU if we have a window and haven't done so yet.
        if self.gpu.is_none() {
            if let Some(window) = &self.window {
                let gpu = pollster::block_on(gpu::Gpu::new(window.clone()));
                self.gpu = Some(gpu);
            }
        }

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.render();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width.max(1), size.height.max(1));
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    // [x] todo!("make an EventLoop and an App, then run the app")
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();

    event_loop.run_app(&mut app).unwrap();
}
