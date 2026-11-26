mod game;
mod render;

use std::collections::HashSet;
use std::time::Instant;

use game::math::Vec2;
use game::world::{PlayerInput, World};
use pixels::wgpu::PresentMode;
use pixels::{PixelsBuilder, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Event, KeyEvent, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
const CHARGE_RATE: f32 = 1.5;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Football Engine - Pass Test")
        .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
        .build(&event_loop)
        .unwrap();

    let surface_texture = SurfaceTexture::new(WIDTH, HEIGHT, &window);
    let mut pixels = PixelsBuilder::new(WIDTH, HEIGHT, surface_texture)
        .present_mode(PresentMode::AutoNoVsync)
        .build()
        .unwrap();

    let mut world = World::standard();
    let mut pressed_keys: HashSet<KeyCode> = HashSet::new();

    let mut is_charging = false;
    let mut charge_amount: f32 = 0.0;
    let mut release_kick: Option<f32> = None;
    let mut switch_triggered = false;

    let mut last_frame = Instant::now();

    let mut fps_timer = Instant::now();
    let mut frame_count: u32 = 0;

    event_loop
        .run(|event, elwt| match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => elwt.exit(),

                WindowEvent::KeyboardInput {
                    event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat,
                        ..
                    },
                    ..
                } => match state {
                    ElementState::Pressed => {
                        pressed_keys.insert(code);
                        if !repeat {
                            if code == KeyCode::Space {
                                is_charging = true;
                                charge_amount = 0.0;
                            }
                            if code == KeyCode::KeyQ {
                                switch_triggered = true;
                            }
                        }
                    }
                    ElementState::Released => {
                        pressed_keys.remove(&code);
                        if code == KeyCode::Space && is_charging {
                            is_charging = false;
                            release_kick = Some(charge_amount);
                            charge_amount = 0.0;
                        }
                    }
                },

                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    let dt = (now - last_frame).as_secs_f32().min(0.05);
                    last_frame = now;

                    if is_charging {
                        charge_amount = (charge_amount + dt * CHARGE_RATE).min(1.0);
                    }

                    let mut move_dir = Vec2::zero();
                    if pressed_keys.contains(&KeyCode::KeyW) {
                        move_dir.y += 1.0;
                    }
                    if pressed_keys.contains(&KeyCode::KeyS) {
                        move_dir.y -= 1.0;
                    }
                    if pressed_keys.contains(&KeyCode::KeyA) {
                        move_dir.x -= 1.0;
                    }
                    if pressed_keys.contains(&KeyCode::KeyD) {
                        move_dir.x += 1.0;
                    }

                    let (kick_pressed, kick_power) = match release_kick.take() {
                        Some(power) => (true, power),
                        None => (false, 0.0),
                    };

                    let input = PlayerInput {
                        move_dir,
                        sprint: pressed_keys.contains(&KeyCode::ShiftLeft),
                        kick_pressed,
                        kick_power,
                        switch_player: switch_triggered,
                    };

                    switch_triggered = false;

                    world.update(dt, input);
                    render::draw_world(&world, charge_amount, pixels.frame_mut(), WIDTH, HEIGHT);

                    if pixels.render().is_err() {
                        elwt.exit();
                    }

                    frame_count += 1;
                    let elapsed = fps_timer.elapsed().as_secs_f32();
                    if elapsed >= 1.0 {
                        let fps = frame_count as f32 / elapsed;
                        window.set_title(&format!("Football Rust | FPS: {:.0}", fps));
                        frame_count = 0;
                        fps_timer = Instant::now();
                    }
                }
                _ => {}
            },

            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        })
        .unwrap();
}