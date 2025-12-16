use std::sync::Arc;

pub struct Window {
    pub handle: Arc<dyn winit::window::Window>,
    cursor_locked: bool,
}

impl Window {
    pub fn new(event_loop: &dyn winit::event_loop::ActiveEventLoop) -> anyhow::Result<Self> {
        let attributes = winit::window::WindowAttributes::default();
        Ok(Self {
            handle: Arc::from(event_loop.create_window(attributes)?),
            cursor_locked: false,
        })
    }

    pub fn set_cursor_lock(&mut self, lock: bool) -> anyhow::Result<()> {
        use winit::window::CursorGrabMode;
        if lock {
            self.handle.set_cursor_visible(false);
            self.handle
                .set_cursor_grab(CursorGrabMode::Confined)
                .or_else(|_| self.handle.set_cursor_grab(CursorGrabMode::Locked))?;
        } else {
            self.handle.set_cursor_visible(true);
            self.handle.set_cursor_grab(CursorGrabMode::None)?;
        }
        self.cursor_locked = lock;
        Ok(())
    }

    pub fn size(&self) -> winit::dpi::PhysicalSize<u32> {
        self.handle.surface_size()
    }

    pub fn cursor_locked(&self) -> bool {
        self.cursor_locked
    }
}
