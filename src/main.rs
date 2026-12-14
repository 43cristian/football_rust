use football_rust::{Engine, Key};
use pixels::wgpu::PresentMode;
use pixels::{PixelsBuilder, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Event, KeyEvent, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 600;

fn map_winit_key(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::KeyW => Some(Key::W),
        KeyCode::KeyA => Some(Key::A),
        KeyCode::KeyS => Some(Key::S),
        KeyCode::KeyD => Some(Key::D),
        KeyCode::ArrowUp => Some(Key::Up),
        KeyCode::ArrowDown => Some(Key::Down),
        KeyCode::ArrowLeft => Some(Key::Left),
        KeyCode::ArrowRight => Some(Key::Right),
        KeyCode::Space => Some(Key::Space),
        KeyCode::ShiftLeft => Some(Key::ShiftLeft),
        KeyCode::KeyQ => Some(Key::Q),
        KeyCode::KeyE => Some(Key::E),
        KeyCode::KeyJ => Some(Key::J),
        KeyCode::KeyK => Some(Key::K),
        _ => None,
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Football Rust")
        .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
        .build(&event_loop)
        .unwrap();

    let surface_texture = SurfaceTexture::new(WIDTH, HEIGHT, &window);
    let mut pixels = PixelsBuilder::new(WIDTH, HEIGHT, surface_texture)
        .present_mode(PresentMode::AutoNoVsync)
        .build()
        .unwrap();

    let mut engine = Engine::new(WIDTH, HEIGHT);

    event_loop
        .run(|event, elwt| match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => elwt.exit(),

                WindowEvent::Focused(false) => engine.on_focus_lost(),

                WindowEvent::KeyboardInput {
                    event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat,
                        ..
                    },
                    ..
                } => {
                    if let Some(key) = map_winit_key(code) {
                        match state {
                            ElementState::Pressed => engine.on_key_pressed(key, repeat),
                            ElementState::Released => engine.on_key_released(key),
                        }
                    }
                }

                WindowEvent::RedrawRequested => {
                    engine.update();

                    if let Some(fps) = engine.render(pixels.frame_mut()) {
                        window.set_title(&format!("Football Rust | FPS: {:.0}", fps));
                    }

                    if pixels.render().is_err() {
                        elwt.exit();
                    }
                }
                _ => {}
            },

            Event::AboutToWait => window.request_redraw(),
            _ => {}
        })
        .unwrap();
}