use super::camera::Camera;
use super::canvas::Canvas;
use crate::game::entities::Pitch;
use crate::game::math::Vec2;

const GRASS_COLOR: [u8; 4] = [34, 139, 34, 255];
const LINE_COLOR: [u8; 4] = [240, 240, 240, 255];
const LINE_THICKNESS: i32 = 2;
const CENTER_CIRCLE_RADIUS: f32 = 9.15;

pub fn draw(canvas: &mut Canvas, camera: &Camera, pitch: &Pitch) {
    canvas.clear(GRASS_COLOR);

    let hw = pitch.half_width();
    let hl = pitch.half_length();

    let top_left = camera.project(Vec2::new(-hw, hl));
    let top_right = camera.project(Vec2::new(hw, hl));
    let bottom_left = camera.project(Vec2::new(-hw, -hl));
    let bottom_right = camera.project(Vec2::new(hw, -hl));

    canvas.draw_line(top_left, top_right, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(bottom_left, bottom_right, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(top_left, bottom_left, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(top_right, bottom_right, LINE_THICKNESS, LINE_COLOR);

    let mid_top = camera.project(Vec2::new(0.0, hl));
    let mid_bottom = camera.project(Vec2::new(0.0, -hl));
    canvas.draw_line(mid_top, mid_bottom, LINE_THICKNESS, LINE_COLOR);

    draw_world_circle(canvas, camera, Vec2::zero(), CENTER_CIRCLE_RADIUS);
    draw_boxes(canvas, camera, pitch);
}

fn draw_world_circle(canvas: &mut Canvas, camera: &Camera, center: Vec2, radius_m: f32) {
    let segments = 96;
    let mut prev = camera.project(Vec2::new(center.x + radius_m, center.y));

    for s in 1..=segments {
        let angle = (s as f32 / segments as f32) * std::f32::consts::TAU;
        let p = Vec2::new(
            center.x + radius_m * angle.cos(),
            center.y + radius_m * angle.sin(),
        );
        let curr = camera.project(p);
        canvas.draw_line(prev, curr, LINE_THICKNESS, LINE_COLOR);
        prev = curr;
    }
}

fn draw_boxes(canvas: &mut Canvas, camera: &Camera, pitch: &Pitch) {
    let up_right_corner = camera.project(Vec2::new(pitch.half_width() - pitch.box_width(), pitch.half_box_length()));
    let down_right_corner = camera.project(Vec2::new(pitch.half_width() - pitch.box_width(), - pitch.half_box_length()));
    let up_right_line = camera.project(Vec2::new(pitch.half_width(), pitch.half_box_length()));
    let down_right_line = camera.project(Vec2::new(pitch.half_width(), - pitch.half_box_length()));
    let up_left_corner = camera.project(Vec2::new(- pitch.half_width() + pitch.box_width(), pitch.half_box_length()));
    let down_left_corner = camera.project(Vec2::new(- pitch.half_width() + pitch.box_width(), - pitch.half_box_length()));
    let up_left_line = camera.project(Vec2::new(- pitch.half_width(), pitch.half_box_length()));
    let down_left_line = camera.project(Vec2::new(- pitch.half_width(), - pitch.half_box_length()));

    canvas.draw_line(up_right_corner, down_right_corner, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(up_right_corner, up_right_line, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(down_right_corner, down_right_line, LINE_THICKNESS, LINE_COLOR);

    canvas.draw_line(up_left_corner, down_left_corner, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(up_left_corner, up_left_line, LINE_THICKNESS, LINE_COLOR);
    canvas.draw_line(down_left_corner, down_left_line, LINE_THICKNESS, LINE_COLOR);
}
