use crate::game::entities::Pitch;
use crate::game::math::{Vec2, Vec3};

const PADDING_PX: f32 = 25.0;
const PITCH_TILT_Y: f32 = 0.65;
const HEIGHT_SCALE_Z: f32 = 0.75;
const PERSPECTIVE_STRENGTH: f32 = 0.007;

const ZOOM: f32 = 1.85;
const DEADZONE_X: f32 = 2.0;
const FOLLOW_SPEED: f32 = 2.0;
const GOAL_MARGIN_X: f32 = 1.0;
const MAX_YAW_RAD: f32 = 0.11;

pub struct Camera {
    screen_w: f32,
    screen_h: f32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    max_offset_x: f32,
}

impl Camera {
    pub fn fit_pitch(pitch: &Pitch, width: u32, height: u32) -> Self {
        let avail_w = width as f32 - 2.0 * PADDING_PX;
        let avail_h = height as f32 - 2.0 * PADDING_PX;

        let bottom_persp = Self::persp_at(-pitch.half_length());
        let top_persp = Self::persp_at(pitch.half_length());

        let scale_x = avail_w / (pitch.half_width() * 2.0 * bottom_persp);
        let scale_y = avail_h / (pitch.half_length() * PITCH_TILT_Y * (bottom_persp + top_persp));

        let scale = scale_x.min(scale_y) * ZOOM;
        let visible_half_w = (width as f32 * 0.5) / (scale * bottom_persp);
        let max_offset_x = (pitch.half_width() + GOAL_MARGIN_X - visible_half_w).max(0.0);

        Self {
            screen_w: width as f32,
            screen_h: height as f32,
            scale,
            offset_x: 0.0,
            offset_y: -6.0,
            max_offset_x,
        }
    }

    pub fn follow(&mut self, ball_x: f32, dt: f32) {
        let diff = ball_x - self.offset_x;

        let target_x = if diff > DEADZONE_X {
            ball_x - DEADZONE_X
        } else if diff < -DEADZONE_X {
            ball_x + DEADZONE_X
        } else {
            self.offset_x
        };

        let clamped_target = target_x.clamp(-self.max_offset_x, self.max_offset_x);
        let t = 1.0 - (-FOLLOW_SPEED * dt).exp();
        self.offset_x += (clamped_target - self.offset_x) * t;
    }

    pub fn yaw(&self) -> f32 {
        if self.max_offset_x > 0.0 {
            (self.offset_x / self.max_offset_x) * MAX_YAW_RAD
        } else {
            0.0
        }
    }

    pub fn persp_at(y: f32) -> f32 {
        1.0 / (1.0 + y * PERSPECTIVE_STRENGTH)
    }

    pub fn tilt_y(&self) -> f32 {
        PITCH_TILT_Y
    }

    pub fn project(&self, pos: Vec2) -> (i32, i32) {
        let rel_x = pos.x - self.offset_x;
        let rel_y = pos.y - self.offset_y;

        let angle = self.yaw();
        let (sin_a, cos_a) = angle.sin_cos();
        let rot_x = rel_x * cos_a - rel_y * sin_a;
        let rot_y = rel_x * sin_a + rel_y * cos_a;

        let persp = Self::persp_at(rot_y);
        let sx = (self.screen_w * 0.5 + rot_x * self.scale * persp) as i32;
        let sy = (self.screen_h * 0.5 - rot_y * (self.scale * PITCH_TILT_Y) * persp) as i32;
        (sx, sy)
    }

    pub fn project_3d(&self, pos: Vec3) -> (i32, i32) {
        let persp = Self::persp_at(pos.y);
        let (sx, ground_sy) = self.project(Vec2::new(pos.x, pos.y));
        let sy = ground_sy - (pos.z * self.scale * HEIGHT_SCALE_Z * persp) as i32;
        (sx, sy)
    }
}