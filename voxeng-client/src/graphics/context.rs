use crate::window::Window;

pub struct GraphicsContext {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
}

impl GraphicsContext {
    pub async fn new(window: &Window) -> anyhow::Result<Self> {
        let instance = wgpu::util::new_instance_with_webgpu_detection(
            &wgpu::InstanceDescriptor::from_env_or_default(),
        )
        .await;
        let surface = instance.create_surface(window.handle.clone())?;
        let adapter =
            wgpu::util::initialize_adapter_from_env_or_default(&instance, Some(&surface)).await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;

        let info = adapter.get_info();
        log::info!("Using {} ({:?})", info.name, info.backend);

        Ok(Self {
            device,
            queue,
            surface_config: surface.get_default_config(&adapter, 0, 0).unwrap(),
            surface,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
        }
    }

    #[must_use]
    pub fn begin_frame(&self) -> FrameContext {
        let output = self.surface.get_current_texture().unwrap_or_else(|_| {
            // Surface lost or something so reconfigure and try to reobtain
            self.surface.configure(&self.device, &self.surface_config);
            self.surface
                .get_current_texture()
                .expect("Failed to get surface texture")
        });
        FrameContext {
            encoder: self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default()),
            output_view: output
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default()),
            output,
        }
    }

    pub fn end_frame(&self, frame: FrameContext) {
        self.queue.submit([frame.encoder.finish()]);
        frame.output.present();
    }
}

pub struct FrameContext {
    encoder: wgpu::CommandEncoder,
    output: wgpu::SurfaceTexture,
    output_view: wgpu::TextureView,
}

impl FrameContext {
    pub fn begin_render_pass(&mut self) -> wgpu::RenderPass<'_> {
        self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.output_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        })
    }
}
