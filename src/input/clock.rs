use std::time::Instant;

const MAX_DT: f32 = 0.05;

pub struct FrameClock {
    last_frame: Instant,
    fps_timer: Instant,
    frame_count: u32,
}

impl FrameClock {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            last_frame: now,
            fps_timer: now,
            frame_count: 0,
        }
    }

    pub fn tick(&mut self) -> f32 {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(MAX_DT);
        self.last_frame = now;
        dt
    }

    pub fn record_frame(&mut self) -> Option<f32> {
        self.frame_count += 1;
        let elapsed = self.fps_timer.elapsed().as_secs_f32();
        if elapsed >= 1.0 {
            let fps = self.frame_count as f32 / elapsed;
            self.frame_count = 0;
            self.fps_timer = Instant::now();
            Some(fps)
        } else {
            None
        }
    }
}