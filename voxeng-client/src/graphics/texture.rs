use image::GenericImageView;
use wgpu::util::DeviceExt;

use crate::graphics::context::GraphicsContext;

pub struct Texture {
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
}

impl Texture {
    pub fn from_image(gfx: &GraphicsContext, image: image::DynamicImage) -> Self {
        let (width, height) = image.dimensions();
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let handle = gfx.device.create_texture_with_data(
            &gfx.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &image.into_rgba8(),
        );

        let view = handle.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = gfx
            .device
            .create_sampler(&wgpu::SamplerDescriptor::default());
        Self { view, sampler }
    }
}
