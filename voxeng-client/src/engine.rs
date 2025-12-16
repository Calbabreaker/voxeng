use crate::{
    game::Game,
    graphics::{context::GraphicsContext, state::GraphicsState},
    input::Input,
    time::Time,
    window::Window,
};

pub struct Engine {
    pub window: Window,
    pub gfx: GraphicsContext,
    pub gfx_state: GraphicsState,
    pub input: Input,
    pub time: Time,
}

impl Engine {
    pub async fn new(window: Window) -> anyhow::Result<Self> {
        let gfx = GraphicsContext::new(&window).await?;
        Ok(Self {
            gfx_state: GraphicsState::new(&gfx.device),
            gfx,
            window,
            time: Time::default(),
            input: Input::default(),
        })
    }

    pub fn update(&mut self, game: &mut Game) {
        self.time.update();
        game.update(self);
        self.gfx_state.update(&self.gfx);
        self.input.update();
    }

    pub fn render(&self, game: &mut Game) {
        let mut frame = self.gfx.begin_frame();

        game.render(&mut frame, self);

        self.window.handle.pre_present_notify();
        self.gfx.end_frame(frame);
        self.window.handle.request_redraw();
    }

    pub fn window_event(&mut self, event: &winit::event::WindowEvent) {
        match event {
            winit::event::WindowEvent::SurfaceResized(size) => {
                self.gfx.resize(size.width, size.height);
                self.gfx_state.resize(size.width, size.height);
            }
            _ => self.input.window_event(event),
        }
    }
}
