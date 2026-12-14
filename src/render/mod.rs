mod camera;
mod canvas;
mod entities;
mod pitch;

use crate::game::world::World;
use camera::Camera;
use canvas::Canvas;
use crate::game::entities::Pitch;

pub struct Renderer {
    width: u32,
    height: u32,
    camera: Camera,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            camera: Camera::fit_pitch(&Pitch::standard(), width, height),
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.camera = Camera::fit_pitch(&Pitch::standard(), width, height);
    }

    pub fn draw(&mut self, world: &World, frame: &mut [u8], dt: f32) {
        self.camera.follow(world.ball().pos().x, dt);
        let mut canvas = Canvas::new(frame, self.width, self.height);

        pitch::draw(&mut canvas, &self.camera, world.pitch());
        entities::draw(&mut canvas, &self.camera, world);
    }
}