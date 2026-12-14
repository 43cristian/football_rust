use gilrs::{Gamepad, GamepadId};
use crate::game::config::PhysicsConfig;
use crate::game::world::World;
use crate::input::clock::FrameClock;
use crate::input::{GamepadPoller, InputController, Key, KeyBindings};
use crate::render::Renderer;

pub struct Engine {
    world: World,
    renderer: Renderer,
    input: InputController,
    clock: FrameClock,
    gamepad: GamepadPoller,
    last_dt: f32,
}

impl Engine {
    pub fn new(width: u32, height: u32) -> Self {
        Self::with_settings(width, height, PhysicsConfig::default(), KeyBindings::default())
    }

    pub fn with_settings(
        width: u32,
        height: u32,
        config: PhysicsConfig,
        bindings: KeyBindings,
    ) -> Self {
        Self {
            world: World::standard(config),
            renderer: Renderer::new(width, height),
            input: InputController::new(bindings),
            clock: FrameClock::new(),
            gamepad: GamepadPoller::new(),
            last_dt: 0.0,
        }
    }

    pub fn on_key_pressed(&mut self, key: Key, is_repeat: bool) {
        self.input.press(key, is_repeat);
    }

    pub fn on_key_released(&mut self, key: Key) {
        self.input.release(key);
    }

    pub fn on_focus_lost(&mut self) {
        self.input.clear();
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
    }

    pub fn update(&mut self) {
        let dt = self.clock.tick();
        self.gamepad.poll(&mut self.input);
        self.last_dt = dt;
        let command = self.input.sample_command();
        self.world.update(dt, command);
    }

    pub fn render(&mut self, frame: &mut [u8]) -> Option<f32> {
        self.renderer.draw(&self.world, frame, self.last_dt);
        self.clock.record_frame()
    }
}