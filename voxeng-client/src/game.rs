use winit::keyboard::KeyCode;

use crate::{engine::Engine, graphics::context::FrameContext, world::World};

pub struct Game {
    world: World,
}

impl Game {
    pub fn new(engine: &Engine) -> Self {
        Self {
            world: World::new(engine),
        }
    }

    pub fn update(&mut self, engine: &mut Engine) {
        if engine.input.key().just_pressed(KeyCode::Escape) {
            let result = engine
                .window
                .set_cursor_lock(!engine.window.cursor_locked());
            if let Err(err) = result {
                log::error!("Failed to lock cursor: {err}")
            }
        }

        let player = self.world.get_player();
        let input =
            engine
                .input
                .key_vector(KeyCode::KeyD, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyW);
        let (yaw_sin, yaw_cos) = player.transform.rotation.x.sin_cos();
        let forward = glam::vec3(yaw_sin, 0., yaw_cos);
        player.force += input.y * forward + input.x * forward.cross(glam::Vec3::Y);
        if engine.input.key().pressed(KeyCode::Space) {
            player.force.y = 1.;
        } else if engine.input.key().pressed(KeyCode::ShiftLeft) {
            player.force.y = -1.;
        }
        self.world.update(engine);
    }

    pub fn render(&mut self, frame: &mut FrameContext, engine: &Engine) {
        self.world.render(frame, engine);
    }

    pub fn device_event(&mut self, event: &winit::event::DeviceEvent) {
        const SENSITIVITY: f32 = 0.005;
        const PITCH_MAX: f32 = f32::to_radians(89.);
        if let winit::event::DeviceEvent::PointerMotion { delta } = event {
            let player_rot = &mut self.world.get_player().transform.rotation;
            player_rot.x += delta.0 as f32 * SENSITIVITY;
            player_rot.y =
                (player_rot.y - delta.1 as f32 * SENSITIVITY).clamp(-PITCH_MAX, PITCH_MAX);
        }
    }
}
