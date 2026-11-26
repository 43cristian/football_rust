use crate::game::entities::{Ball, Pitch, Player};
use crate::game::math::{Vec2, Vec3};
use crate::game::world::{PlayerInput, World};

const PADDING_PX: f32 = 25.0;
const LINE_COLOR: [u8; 4] = [240, 240, 240, 255];
const LINE_THICKNESS: i32 = 2;

const PITCH_TILT_Y: f32 = 0.65;
const HEIGHT_SCALE_Z: f32 = 0.75;
const PERSPECTIVE_STRENGTH: f32 = 0.007;

fn perspective_factor(y: f32) -> f32 {
    1.0 / (1.0 + y * PERSPECTIVE_STRENGTH)
}

fn world_to_screen(pos: Vec2, screen_w: u32, screen_h: u32, scale: f32) -> (i32, i32) {
    let persp = perspective_factor(pos.y);
    let sx = (screen_w as f32 * 0.5 + pos.x * scale * persp) as i32;
    let sy = (screen_h as f32 * 0.5 - pos.y * (scale * PITCH_TILT_Y) * persp) as i32;
    (sx, sy)
}

fn world_to_screen_z(pos: Vec3, screen_w: u32, screen_h: u32, scale: f32) -> (i32, i32) {
    let persp = perspective_factor(pos.y);
    let (sx, ground_sy) = world_to_screen(Vec2::new(pos.x, pos.y), screen_w, screen_h, scale);
    let sy = ground_sy - (pos.z * scale * HEIGHT_SCALE_Z * persp) as i32;
    (sx, sy)
}

fn put_pixel(frame: &mut [u8], width: u32, height: u32, x: i32, y: i32, color: [u8; 4]) {
    if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
        let idx = ((y as u32 * width + x as u32) * 4) as usize;
        frame[idx..idx + 4].copy_from_slice(&color);
    }
}

fn draw_line(frame: &mut [u8], width: u32, height: u32, mut x0: i32, mut y0: i32, x1: i32, y1: i32, thickness: i32, color: [u8; 4]) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let r = thickness / 2;

    loop {
        for oy in -r..=(thickness - r - 1) {
            for ox in -r..=(thickness - r - 1) {
                put_pixel(frame, width, height, x0 + ox, y0 + oy, color);
            }
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn draw_circle(frame: &mut [u8], width: u32, height: u32, cx: i32, cy: i32, radius: i32, color: [u8; 4]) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= radius * radius {
                put_pixel(frame, width, height, cx + dx, cy + dy, color);
            }
        }
    }
}

fn draw_ellipse(frame: &mut [u8], width: u32, height: u32, cx: i32, cy: i32, rx: i32, ry: i32, color: [u8; 4]) {
    if rx <= 0 || ry <= 0 {
        return;
    }
    let rx2 = (rx * rx) as f32;
    let ry2 = (ry * ry) as f32;
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let norm = (dx * dx) as f32 / rx2 + (dy * dy) as f32 / ry2;
            if norm <= 1.0 {
                put_pixel(frame, width, height, cx + dx, cy + dy, color);
            }
        }
    }
}

fn draw_world_circle_outline(frame: &mut [u8], width: u32, height: u32, center: Vec2, radius_m: f32, scale: f32, thickness: i32, color: [u8; 4]) {
    let segments = 96;
    let mut prev = world_to_screen(
        Vec2::new(center.x + radius_m, center.y),
        width,
        height,
        scale,
    );
    for s in 1..=segments {
        let angle = (s as f32 / segments as f32) * std::f32::consts::TAU;
        let p = Vec2::new(
            center.x + radius_m * angle.cos(),
            center.y + radius_m * angle.sin(),
        );
        let curr = world_to_screen(p, width, height, scale);
        draw_line(frame, width, height, prev.0, prev.1, curr.0, curr.1, thickness, color);
        prev = curr;
    }
}

pub fn draw_world(world: &World, charge: f32, frame: &mut [u8], width: u32, height: u32) {
    for pixel in frame.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[34, 139, 34, 255]);
    }

    let avail_w = width as f32 - 2.0 * PADDING_PX;
    let avail_h = height as f32 - 2.0 * PADDING_PX;

    let bottom_persp = perspective_factor(-world.pitch.half_length);
    let top_persp = perspective_factor(world.pitch.half_length);

    let scale_x = avail_w / (world.pitch.half_width * 2.0 * bottom_persp);
    let scale_y = avail_h / (world.pitch.half_length * PITCH_TILT_Y * (bottom_persp + top_persp));
    let scale = scale_x.min(scale_y);

    let top_left = world_to_screen(Vec2::new(-world.pitch.half_width, world.pitch.half_length), width, height, scale);
    let top_right = world_to_screen(Vec2::new(world.pitch.half_width, world.pitch.half_length), width, height, scale);
    let bottom_left = world_to_screen(Vec2::new(-world.pitch.half_width, -world.pitch.half_length), width, height, scale);
    let bottom_right = world_to_screen(Vec2::new(world.pitch.half_width, -world.pitch.half_length), width, height, scale);

    draw_line(frame, width, height, top_left.0, top_left.1, top_right.0, top_right.1, LINE_THICKNESS, LINE_COLOR);
    draw_line(frame, width, height, bottom_left.0, bottom_left.1, bottom_right.0, bottom_right.1, LINE_THICKNESS, LINE_COLOR);
    draw_line(frame, width, height, top_left.0, top_left.1, bottom_left.0, bottom_left.1, LINE_THICKNESS, LINE_COLOR);
    draw_line(frame, width, height, top_right.0, top_right.1, bottom_right.0, bottom_right.1, LINE_THICKNESS, LINE_COLOR);

    let mid_top = world_to_screen(Vec2::new(0.0, world.pitch.half_length), width, height, scale);
    let mid_bottom = world_to_screen(Vec2::new(0.0, -world.pitch.half_length), width, height, scale);
    draw_line(frame, width, height, mid_top.0, mid_top.1, mid_bottom.0, mid_bottom.1, LINE_THICKNESS, LINE_COLOR);
    draw_world_circle_outline(frame, width, height, Vec2::zero(), 9.15, scale, LINE_THICKNESS, LINE_COLOR);

    let mut order: Vec<usize> = (0..world.players.len()).collect();
    order.sort_by(|&a, &b| world.players[b].pos.y.total_cmp(&world.players[a].pos.y));

    for i in order {
        let player = &world.players[i];
        let persp = perspective_factor(player.pos.y);
        let (px, py) = world_to_screen(player.pos, width, height, scale);

        let sel_rx = (13.0 * persp) as i32;
        let sel_ry = (13.0 * PITCH_TILT_Y * persp) as i32;
        let body_r = (9.0 * persp).max(4.0) as i32;
        let body_lift = (4.0 * persp) as i32;

        if i == world.controlled_idx {
            draw_ellipse(frame, width, height, px, py + 2, sel_rx, sel_ry, [255, 220, 0, 255]);

            if charge > 0.0 {
                let bar_w = 28;
                let bar_h = 4;
                let filled_w = (bar_w as f32 * charge) as i32;
                let start_x = px - bar_w / 2;
                let start_y = py + sel_ry + 6;

                let fill_color = if charge < 0.4 {
                    [50, 230, 50, 255]
                } else if charge < 0.75 {
                    [255, 210, 0, 255]
                } else {
                    [255, 45, 0, 255]
                };

                for dx in 0..bar_w {
                    let color = if dx <= filled_w { fill_color } else { [25, 25, 25, 255] };
                    for dy in 0..bar_h {
                        put_pixel(frame, width, height, start_x + dx, start_y + dy, color);
                    }
                }
            }
        } else {
            let sh_rx = (10.0 * persp) as i32;
            let sh_ry = (10.0 * PITCH_TILT_Y * persp) as i32;
            draw_ellipse(frame, width, height, px, py + 2, sh_rx, sh_ry, [20, 90, 20, 255]);
        }

        let body_color = [220, 50, 50, 255];
        draw_circle(frame, width, height, px, py - body_lift, body_r, body_color);

        let nose_pos = player.pos.add(player.facing.scale(0.8));
        let (nx, ny) = world_to_screen(nose_pos, width, height, scale);
        let nose_r = (3.0 * persp).max(2.0) as i32;
        draw_circle(frame, width, height, nx, ny - body_lift, nose_r, [255, 255, 255, 255]);
    }

    let ball_persp = perspective_factor(world.ball.pos.y);
    let (shadow_x, shadow_y) = world_to_screen(Vec2::new(world.ball.pos.x, world.ball.pos.y), width, height, scale);
    let sh_rx = (6.0 * ball_persp).max(2.0) as i32;
    let sh_ry = (6.0 * PITCH_TILT_Y * ball_persp).max(2.0) as i32;
    draw_ellipse(frame, width, height, shadow_x, shadow_y, sh_rx, sh_ry, [15, 75, 15, 255]);

    let (bx, by) = world_to_screen_z(world.ball.pos, width, height, scale);
    let ball_radius = ((5.0 + world.ball.pos.z * 0.5) * ball_persp).max(3.0) as i32;
    draw_circle(frame, width, height, bx, by, ball_radius, [255, 255, 255, 255]);
}