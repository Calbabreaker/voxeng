pub struct Camera {
    pub fov_radians: f32,
    pub near: f32,
    pub far: f32,
    aspect_ratio: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            fov_radians: f32::to_radians(60.),
            near: 0.01,
            far: 1000.,
            aspect_ratio: 0.,
        }
    }
}

impl Camera {
    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect_ratio = (width as f32) / (height as f32);
    }

    pub fn projection(&self) -> glam::Mat4 {
        debug_assert_ne!(self.aspect_ratio, 0., "aspect ratio was not set");
        glam::Mat4::perspective_lh(self.fov_radians, self.aspect_ratio, self.near, self.far)
    }
}
