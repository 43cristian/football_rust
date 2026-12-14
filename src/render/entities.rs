use super::camera::Camera;
use super::canvas::{Canvas, PlayerPalette, Sprite};
use crate::game::entities::Ball;
use crate::game::math::{Vec2, Vec3};
use crate::game::world::World;
use std::sync::OnceLock;

const SELECTION_COLOR: [u8; 4] = [255, 220, 0, 255];
const PLAYER_SHADOW_COLOR: [u8; 4] = [20, 90, 20, 255];
const BALL_SHADOW_COLOR: [u8; 4] = [15, 75, 15, 255];
const BALL_COLOR: [u8; 4] = [255, 255, 255, 255];
const CHARGE_BG_COLOR: [u8; 4] = [25, 25, 25, 255];
const SPRITE_SCALE: f32 = 1.2;

enum RenderItem {
    Player(usize),
    Ball,
}

pub fn draw(canvas: &mut Canvas, camera: &Camera, world: &World) {
    draw_world_entities(canvas, camera, world);
    draw_goals(canvas, camera, world);
    draw_score_bug(canvas, world);
}

fn draw_score_bug(canvas: &mut Canvas, world: &World) {
    let text_x = 50;
    let text_y = 30;
    let font_size = 35.0;
    let pad = 6;
    let bar_w = 6;
    let bar_h = 30;
    let gap = 10;

    let (team_min, team_max) = canvas.measure_text("OOO", font_size);
    let team_w = team_max - team_min;

    let (digit_min, digit_max) = canvas.measure_text("0", font_size);
    let score_w = digit_max - digit_min;

    let (dash_min, dash_max) = canvas.measure_text("-", font_size);
    let dash_w = dash_max - dash_min;

    let home_bar_x = text_x;
    let home_name_x = home_bar_x + bar_w + pad;
    let home_goals_x = home_name_x + team_w + gap;
    let dash_x = home_goals_x + score_w + pad;
    let away_goals_x = dash_x + dash_w + pad;
    let away_name_x = away_goals_x + score_w + gap;
    let away_bar_x = away_name_x + team_w + pad;

    let bg_x = home_bar_x - pad;
    let bg_y = text_y - pad;
    let bg_w = (away_bar_x + bar_w + pad) - bg_x;
    let bg_h = bar_h + pad * 2;
    canvas.blend_rect(bg_x, bg_y, bg_w, bg_h, [0, 0, 0, 80]);

    // Home kit
    let [r, g, b] = world.home_team().kit().jersey();
    canvas.draw_rect(home_bar_x, text_y, bar_w, bar_h, [r, g, b, 255]);

    // Away kit
    let [r, g, b] = world.away_team().kit().jersey();
    canvas.draw_rect(away_bar_x, text_y, bar_w, bar_h, [r, g, b, 255]);

    let draw_centered = |canvas: &mut Canvas, s: &str, slot_x: i32, slot_w: i32| {
        let (min_x, max_x) = canvas.measure_text(s, font_size);
        let w = max_x - min_x;
        let x = slot_x + (slot_w - w) / 2 - min_x;
        canvas.draw_text(s, (x, text_y), font_size, [255, 255, 255, 255]);
    };

    draw_centered(canvas, world.home_team().short_name(), home_name_x, team_w);
    draw_centered(canvas, &world.home_team_goals().to_string(), home_goals_x, score_w);
    draw_centered(canvas, "-", dash_x, dash_w);
    draw_centered(canvas, &world.away_team_goals().to_string(), away_goals_x, score_w);
    draw_centered(canvas, world.away_team().short_name(), away_name_x, team_w);

    canvas.blend_rect(bg_x + bg_w + gap, bg_y, bg_w / 2 - gap, bg_h, [0, 0, 0, 80]);
    draw_centered(canvas, "45:00", bg_x + bg_w + gap, bg_w / 2 - gap);
}

fn draw_world_entities(canvas: &mut Canvas, camera: &Camera, world: &World) {
    let players = world.players();
    let ball = world.ball();

    let mut items: Vec<(f32, RenderItem)> = Vec::with_capacity(players.len() + 1);
    for (i, p) in players.iter().enumerate() {
        items.push((p.pos().y, RenderItem::Player(i)));
    }
    items.push((ball.pos().y, RenderItem::Ball));

    items.sort_by(|a, b| b.0.total_cmp(&a.0));

    let charge = world.charge_ratio();
    let tilt = camera.tilt_y();
    let sprites = idle_east_sprites();
    let base_time = world.anim_time();

    for (_, item) in items {
        match item {
            RenderItem::Ball => draw_ball(canvas, camera, ball),
            RenderItem::Player(i) => {
                let player = &players[i];
                let persp = Camera::persp_at(player.pos().y);
                let (px, py) = camera.project(player.pos());

                if i == world.controlled_idx() {
                    let sh_rx = (5.0 * persp) as i32;
                    let sh_ry = (5.0 * tilt * persp) as i32;
                    canvas.draw_triangle((px, py - 50), sh_rx, SELECTION_COLOR);
                    canvas.draw_ellipse((px, py + 2), sh_rx, sh_ry, PLAYER_SHADOW_COLOR);

                    if charge > 0.0 {
                        draw_charge_bar(canvas, px, py + sh_rx + 6, charge);
                    }
                } else {
                    let sh_rx = (5.0 * persp) as i32;
                    let sh_ry = (5.0 * tilt * persp) as i32;
                    canvas.draw_ellipse((px, py + 2), sh_rx, sh_ry, PLAYER_SHADOW_COLOR);
                }

                let team_kit = world.team_kit(player.team());
                let palette = PlayerPalette::new(team_kit, player.appearance());

                let frame_idx = (((base_time + i as f32 * 0.17) / 0.5) as usize) % 2;
                let sprite = &sprites[frame_idx];

                let flip_x = player.facing().x < 0.0;
                canvas.draw_sprite(sprite, (px, py + 2), SPRITE_SCALE * persp, flip_x, &palette);
            }
        }
    }
}

fn idle_east_sprites() -> &'static [Sprite; 2] {
    static SPRITES: OnceLock<[Sprite; 2]> = OnceLock::new();
    SPRITES.get_or_init(|| {
        [
            Sprite::from_png_bytes(include_bytes!("../assets/player_sprites/idle-east11.png")),
            Sprite::from_png_bytes(include_bytes!("../assets/player_sprites/idle-east12.png")),
        ]
    })
}

fn draw_players(canvas: &mut Canvas, camera: &Camera, world: &World) {
    let players = world.players();
    let mut order: Vec<usize> = (0..players.len()).collect();
    order.sort_by(|&a, &b| players[b].pos().y.total_cmp(&players[a].pos().y));

    let charge = world.charge_ratio();
    let tilt = camera.tilt_y();
    let sprites = idle_east_sprites();
    let base_time = world.anim_time();

    for i in order {
        let player = &players[i];
        let persp = Camera::persp_at(player.pos().y);
        let (px, py) = camera.project(player.pos());

        if i == world.controlled_idx() {
            let sel_rx = (6.0 * persp) as i32;
            let sel_ry = (6.0 * tilt * persp) as i32;
            canvas.draw_ellipse((px, py + 2), sel_rx, sel_ry, SELECTION_COLOR);

            if charge > 0.0 {
                draw_charge_bar(canvas, px, py + sel_ry + 6, charge);
            }
        } else {
            let sh_rx = (5.0 * persp) as i32;
            let sh_ry = (5.0 * tilt * persp) as i32;
            canvas.draw_ellipse((px, py + 2), sh_rx, sh_ry, PLAYER_SHADOW_COLOR);
        }

        let team_kit = world.team_kit(player.team());
        let palette = PlayerPalette::new(team_kit, player.appearance());

        let frame_idx = (((base_time + i as f32 * 0.17) / 0.5) as usize) % 2;
        let sprite = &sprites[frame_idx];

        let flip_x = player.facing().x < 0.0;
        canvas.draw_sprite(sprite, (px, py + 2), SPRITE_SCALE * persp, flip_x, &palette);
    }
}

fn draw_charge_bar(canvas: &mut Canvas, center_x: i32, top_y: i32, charge: f32) {
    let bar_w = 28;
    let bar_h = 2;
    let filled_w = ((bar_w as f32 * charge) as i32).clamp(0, bar_w);
    let start_x = center_x - bar_w / 2;

    let fill_color = if charge < 0.4 {
        [50, 230, 50, 255]
    } else if charge < 0.75 {
        [255, 210, 0, 255]
    } else {
        [255, 45, 0, 255]
    };

    canvas.draw_rect(start_x, top_y, bar_w, bar_h, CHARGE_BG_COLOR);
    if filled_w > 0 {
        canvas.draw_rect(start_x, top_y, filled_w, bar_h, fill_color);
    }
}

fn draw_ball(canvas: &mut Canvas, camera: &Camera, ball: &Ball) {
    let pos = ball.pos();
    let persp = Camera::persp_at(pos.y);
    let shadow = camera.project(Vec2::new(pos.x, pos.y - 0.2));
    let sh_r = (4.5 * persp).max(2.0) as i32;
    canvas.draw_circle(shadow, sh_r, BALL_SHADOW_COLOR);

    let center = camera.project_3d(pos);
    let ball_radius = ((1.0 + pos.z * 0.5) * persp).max(3.0) as i32;
    canvas.draw_circle(center, ball_radius, BALL_COLOR);
}

fn draw_goals(canvas: &mut Canvas, camera: &Camera, world: &World) {
    let post1: f32 = world.pitch().goal_half_width();
    let post2: f32 = -world.pitch().goal_half_width();
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            world.pitch().half_width(),
            post1,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(world.pitch().half_width(), post1, 0.0)),
        2,
        BALL_COLOR,
    );
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            world.pitch().half_width(),
            post2,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(world.pitch().half_width(), post2, 0.0)),
        2,
        BALL_COLOR,
    );
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            -world.pitch().half_width(),
            post1,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(-world.pitch().half_width(), post1, 0.0)),
        2,
        BALL_COLOR,
    );
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            -world.pitch().half_width(),
            post2,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(-world.pitch().half_width(), post2, 0.0)),
        2,
        BALL_COLOR,
    );
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            world.pitch().half_width(),
            post1,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(
            world.pitch().half_width(),
            post2,
            world.pitch().goal_height(),
        )),
        2,
        BALL_COLOR,
    );
    canvas.draw_line(
        camera.project_3d(Vec3::new(
            -world.pitch().half_width(),
            post1,
            world.pitch().goal_height(),
        )),
        camera.project_3d(Vec3::new(
            -world.pitch().half_width(),
            post2,
            world.pitch().goal_height(),
        )),
        2,
        BALL_COLOR,
    );
}