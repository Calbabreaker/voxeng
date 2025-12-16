use winit::event::KeyEvent;

pub struct InputState<T> {
    pressed: std::collections::HashSet<T>,
    just_pressed: std::collections::HashSet<T>,
}

impl<T> Default for InputState<T> {
    fn default() -> Self {
        Self {
            pressed: std::collections::HashSet::new(),
            just_pressed: std::collections::HashSet::new(),
        }
    }
}

impl<T: Eq + std::hash::Hash + Copy> InputState<T> {
    fn set_state(&mut self, code: T, state: winit::event::ElementState) {
        if state.is_pressed() {
            self.pressed.insert(code);
            self.just_pressed.insert(code);
        } else {
            self.pressed.remove(&code);
        }
    }

    fn update(&mut self) {
        self.just_pressed.clear();
    }

    pub fn pressed(&self, code: T) -> bool {
        self.pressed.contains(&code)
    }

    pub fn just_pressed(&self, code: T) -> bool {
        self.just_pressed.contains(&code)
    }
}

#[derive(Default)]
pub struct Input {
    key_state: InputState<winit::keyboard::KeyCode>,
    mouse_state: InputState<winit::event::MouseButton>,
}

impl Input {
    pub fn update(&mut self) {
        self.key_state.update();
        self.mouse_state.update();
    }

    /// Gets an input vector with the specified keycodes for the negative and positive XY.
    pub fn key_vector(
        &self,
        negative_x: winit::keyboard::KeyCode,
        negative_y: winit::keyboard::KeyCode,
        positive_x: winit::keyboard::KeyCode,
        positive_y: winit::keyboard::KeyCode,
    ) -> glam::Vec2 {
        glam::ivec2(
            self.key().pressed(positive_x) as i32 - self.key().pressed(negative_x) as i32,
            self.key().pressed(positive_y) as i32 - self.key().pressed(negative_y) as i32,
        )
        .as_vec2()
        .normalize_or_zero()
    }

    pub fn window_event(&mut self, event: &winit::event::WindowEvent) {
        match event {
            winit::event::WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: winit::keyboard::PhysicalKey::Code(code),
                        state,
                        repeat: false,
                        ..
                    },
                ..
            } => self.key_state.set_state(*code, *state),
            winit::event::WindowEvent::PointerButton {
                button: winit::event::ButtonSource::Mouse(code),
                state,
                ..
            } => {
                self.mouse_state.set_state(*code, *state);
            }
            _ => (),
        }
    }

    pub fn key(&self) -> &InputState<winit::keyboard::KeyCode> {
        &self.key_state
    }

    pub fn mouse(&self) -> &InputState<winit::event::MouseButton> {
        &self.mouse_state
    }
}
