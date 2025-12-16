use crate::time::Time;

#[derive(Default)]
pub struct Transform {
    pub position: glam::Vec3,
    pub rotation: glam::Vec3,
}

impl Transform {
    /// Calculates a view matrix based on the position and rotation
    /// Ignores the z component (roll) of the rotation
    pub fn view(&self) -> glam::Mat4 {
        let (yaw_sin, yaw_cos) = self.rotation.x.sin_cos();
        let (pitch_sin, pitch_cos) = self.rotation.y.sin_cos();
        let forward = glam::vec3(yaw_sin * pitch_cos, pitch_sin, yaw_cos * pitch_cos);
        glam::Mat4::look_to_lh(self.position, forward, glam::Vec3::Y)
    }
}

#[derive(Default)]
pub struct Entity {
    pub transform: Transform,
    pub velocity: glam::Vec3,
    /// Force to apply every update tick
    pub force: glam::Vec3,
}

impl Entity {
    pub fn update(&mut self, time: &Time) {
        const FRICTION: f32 = 20.0;
        let friction_force = self.velocity * FRICTION * time.delta().as_secs_f32();
        self.velocity += self.force - friction_force;
        self.transform.position += self.velocity * time.delta().as_secs_f32();
        self.force = glam::Vec3::ZERO;
    }
}
