use crate::graphics::{camera::Camera, context::GraphicsContext};

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct GlobalUniform {
    view_projection: glam::Mat4,
}

pub struct GraphicsState {
    pub global_bind_group: wgpu::BindGroup,
    pub global_bind_group_layout: wgpu::BindGroupLayout,
    global_uniform: GlobalUniform,
    uniform_buffer: wgpu::Buffer,
    pub camera: Camera,
}

impl GraphicsState {
    pub fn new(device: &wgpu::Device) -> Self {
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            size: std::mem::size_of::<GlobalUniform>() as wgpu::BufferAddress,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        Self {
            global_uniform: GlobalUniform::default(),
            global_bind_group: bind_group,
            global_bind_group_layout: bind_group_layout,
            camera: Camera::default(),
            uniform_buffer,
        }
    }

    pub fn update(&self, gfx: &GraphicsContext) {
        gfx.queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[self.global_uniform]),
        );
    }

    pub fn set_view_matrix(&mut self, view: glam::Mat4) {
        self.global_uniform.view_projection = self.camera.projection() * view;
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.camera.resize(width, height);
    }
}
