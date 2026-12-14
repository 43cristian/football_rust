# football-rust

A 2.5D retro football game written in Rust, built from scratch with a software renderer and custom pixel-art sprites.

## What's in here
- Custom 2.5D perspective projection and camera tracking
- Software framebuffer rendering (primitives, PNG sprite loader, RGB/CMY color remapping for team kits and player appearance)
- 3D ball physics (gravity, bounce, air drag, grass friction, bar collisions, throw-ins, goal kicks)
- Basic player movement, dribbling, passing, shooting, crossing, and player switching
- Controller support
- Work in progress

## Running it
```bash
cargo run --release
