/*  => pseudocode for this file
instance = start wgpu
surface  = the area of our window that wgpu draws into
adapter  = pick a graphics card
device, queue = open a connection to it
config   = set the image size and format
*/

use std::sync::Arc;
use winit::window::Window;

pub struct Gpu {
    surface: wgpu::Surface<'static>, // the part of the window we draw into
    device: wgpu::Device,            // creates GPU resources
    queue: wgpu::Queue,              // sends work to the GPU
    config: wgpu::SurfaceConfiguration, // size, format, vsync
}

impl Gpu {
    pub async fn new(window: Arc<Window>) -> Self {
        // [x] todo!() => initialize wgpu and create the surface, adapter, device, queue, and config.

        // Start wgpu
        let instance = wgpu::Instance::default();

        // create the drawing area for this window.
        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create a surface");

        // Pick a graphics adapter that can draw to this surface.
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("Failed to find a suitable graphics adapter");
        println!("Using adapter: {}", adapter.get_info().name);

        // Open a connection to the adapter and get its command queue.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Mini Renderer Device"),
                ..Default::default()
            })
            .await
            .expect("Failed to create a device");

        // Use the window's current pixel dimensions to configure the surface.
        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("The adapter cannot draw to this surface");

        surface.configure(&device, &config);

        Self {
            surface,
            device,
            queue,
            config,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // [x] todo!() => wgpu requires non-zero surface dimensions.
        if width == 0 || height == 0 {
            return;
        }

        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self) {
        // [x] todo!() => render a frame to the surface.
        /*
        get the next blank image from the surface
        start a list of commands
            clear the image to dark blue
        send the list to the GPU
        show the image in the window
        */

        // Ask the surface for the next image to draw into.
        let (frame, reconfigure_after_present) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => return,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                eprintln!("The surface was lost and needs to be recreated");
                return;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                eprintln!("wgpu reported a surface validation error");
                return;
            }
        };

        // A view is the form of the frame that a render pass uses.
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Record GPU commands into an encoder.
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        // This first pass only clears the window to a solid color.
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Clear Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        // Finish recording, send the commands to the GPU, then show the frame.
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);

        if reconfigure_after_present {
            self.surface.configure(&self.device, &self.config);
        }
    }
}
