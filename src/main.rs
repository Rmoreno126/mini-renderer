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
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    // todo!("make an EventLoop and an App, then run the app")
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();

    event_loop.run_app(&mut app).unwrap();
}
