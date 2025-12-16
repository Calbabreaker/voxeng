use crate::{engine::Engine, game::Game, window::Window};

mod engine;
mod game;
mod graphics;
mod input;
mod time;
mod window;
mod world;

#[derive(Default)]
struct Runner {
    state: Option<(Engine, Game)>,
}

impl winit::application::ApplicationHandler for Runner {
    fn can_create_surfaces(&mut self, event_loop: &dyn winit::event_loop::ActiveEventLoop) {
        let window = Window::new(event_loop).unwrap();
        let mut engine = pollster::block_on(Engine::new(window)).unwrap();
        let game = Game::new(&engine);
        let event = winit::event::WindowEvent::SurfaceResized(engine.window.size());
        engine.window_event(&event);
        self.state = Some((engine, game));
    }

    fn window_event(
        &mut self,
        event_loop: &dyn winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let Some((engine, game)) = self.state.as_mut() {
            match event {
                winit::event::WindowEvent::CloseRequested => event_loop.exit(),
                winit::event::WindowEvent::RedrawRequested => {
                    engine.update(game);
                    engine.render(game);
                }
                _ => engine.window_event(&event),
            }
        };
    }

    fn device_event(
        &mut self,
        _: &dyn winit::event_loop::ActiveEventLoop,
        _: Option<winit::event::DeviceId>,
        event: winit::event::DeviceEvent,
    ) {
        if let Some((_, game)) = self.state.as_mut() {
            game.device_event(&event);
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::builder()
        .filter_level(log::LevelFilter::Warn)
        .filter_module(env!("CARGO_CRATE_NAME"), log::LevelFilter::Trace)
        .init();
    winit::event_loop::EventLoop::new()?.run_app(Runner::default())?;
    Ok(())
}
