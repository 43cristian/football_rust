use super::entities::{Ball, Pitch, Player};
use super::math::{Vec2, Vec3};

const DIR_EPSILON: f32 = 1e-6;
const SPRINT_MULTIPLIER: f32 = 2.0;
const PLAYER_ACCEL_RATE: f32 = 1.5;
const PLAYER_DECEL_RATE: f32 = 4.0;

const KICK_COOLDOWN_TIME: f32 = 0.25;
const KICK_BASE_SPEED: f32 = 5.0;
const KICK_POWER_SPEED_SCALE: f32 = 25.0;
const KICK_BASE_VZ: f32 = 0.0;
const KICK_POWER_VZ_SCALE: f32 = 7.0;

const DRIBBLE_OFFSET: f32 = 0.6;
const PICKUP_MAX_HEIGHT: f32 = 1.2;
const PICKUP_RADIUS: f32 = 1.1;

const GRAVITY: f32 = 9.81;
const MIN_BOUNCE_VZ: f32 = -0.5;
const BOUNCE_RESTITUTION: f32 = 0.75;
const GRASS_FRICTION: f32 = 1.8;
const MIN_BALL_VEL: f32 = 0.02;
const OUT_ERROR: f32 = 10.0;

pub struct World {
    pub pitch: Pitch,
    pub players: Vec<Player>,
    pub controlled_idx: usize,
    pub ball: Ball,
}

impl World {
    pub fn new(pitch: Pitch, players: Vec<Player>, controlled_idx: usize, ball: Ball) -> Self {
        World { pitch, players, controlled_idx, ball }
    }

    pub fn standard() -> Self {
        World {
            pitch: Pitch::standard(),
            players: vec![
                Player::standard(),
                Player {
                    pos: Vec2 { x: 5.0, y: 0.0 },
                    vel: Vec2::zero(),
                    facing: Vec2::new(-1.0, 0.0),
                    max_speed: 10.0,
                },
                Player::standard(),
                Player::standard(),
                Player::standard(),
                Player::standard(),
            ],
            controlled_idx: 0,
            ball: Ball::standard(),
        }
    }

    pub fn update(&mut self, dt: f32, input: PlayerInput) {
        if input.switch_player {
            let mut max_distance = 1e9;
            let mut switch_to = 1;
            let mut distance = 1e9;
            for (i, player) in self.players.iter_mut().enumerate() {
                distance = self.ball.pos.distance(Vec3::new(player.pos.x, player.pos.y, 0.0));
                if distance < max_distance && i != self.controlled_idx {
                    max_distance = distance;
                    switch_to = i;
                }
            }

            self.controlled_idx = switch_to;
        }

        for (i, player) in self.players.iter_mut().enumerate() {
            let is_moving = i == self.controlled_idx && input.move_dir.length_squared() > DIR_EPSILON;

            let target_vel = if i == self.controlled_idx && input.move_dir.length_squared() > DIR_EPSILON {
                let speed = if input.sprint {
                    player.max_speed * SPRINT_MULTIPLIER
                } else {
                    player.max_speed
                };
                let dir = input.move_dir.normalize();
                player.facing = dir;
                dir.scale(speed)
            } else {
                Vec2::zero()
            };

            let rate = if is_moving { PLAYER_ACCEL_RATE } else { PLAYER_DECEL_RATE };
            let accel = (rate * dt).min(1.0);
            player.vel = player.vel.lerp(target_vel, accel);
            player.pos = player.pos.add(player.vel.scale(dt));
        }

        self.ball.kick_cooldown = (self.ball.kick_cooldown - dt).max(0.0);

        if self.ball.owner == Some(self.controlled_idx) && input.kick_pressed {
            self.ball.owner = None;
            self.ball.kick_cooldown = KICK_COOLDOWN_TIME;

            let dir = self.players[self.controlled_idx].facing;
            let speed = KICK_BASE_SPEED + input.kick_power * KICK_POWER_SPEED_SCALE;
            let vz = KICK_BASE_VZ + input.kick_power * KICK_POWER_VZ_SCALE;

            self.ball.vel = Vec3::new(dir.x * speed, dir.y * speed, vz);
        }

        match self.ball.owner {
            Some(idx) => {
                let p = &self.players[idx];
                let ball_xy = p.pos.add(p.facing.scale(DRIBBLE_OFFSET));
                self.ball.pos = Vec3::new(ball_xy.x, ball_xy.y, 0.0);
                self.ball.vel = Vec3::zero();

                self.controlled_idx = idx;
            }

            None => {
                self.ball.pos = self.ball.pos.add(self.ball.vel.scale(dt));
                self.ball.vel.z -= GRAVITY * dt;

                if self.ball.pos.z <= 0.0 {
                    self.ball.pos.z = 0.0;

                    if self.ball.vel.z <= MIN_BOUNCE_VZ {
                        self.ball.vel.z = -self.ball.vel.z * BOUNCE_RESTITUTION;
                        self.ball.vel.x *= 0.8;
                        self.ball.vel.y *= 0.8;
                    } else {
                        self.ball.vel.z = 0.0;
                    }

                    if self.ball.vel.x.abs() <= MIN_BALL_VEL && self.ball.vel.y.abs() <= MIN_BALL_VEL && self.ball.vel.z == 0.0 {
                        self.ball.vel.x = 0.0;
                        self.ball.vel.y = 0.0;
                    } else {
                        let friction = (1.0 - GRASS_FRICTION * dt).max(0.0);
                        self.ball.vel.x *= friction;
                        self.ball.vel.y *= friction;
                    }
                }

                if self.ball.kick_cooldown <= 0.0 && self.ball.pos.z <= PICKUP_MAX_HEIGHT {
                    for (i, p) in self.players.iter().enumerate() {
                        if Vec2::new(self.ball.pos.x, self.ball.pos.y).distance(p.pos) < PICKUP_RADIUS {
                            self.ball.owner = Some(i);
                            break;
                        }
                    }
                }
            }
        }

        if self.ball.pos.x.abs() > self.pitch.half_width + OUT_ERROR || self.ball.pos.y.abs() > self.pitch.half_length + OUT_ERROR {
            self.ball.owner = None;
            self.ball.pos = Vec3::zero();
            self.ball.vel = Vec3::zero();
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerInput {
    pub move_dir: Vec2,
    pub sprint: bool,
    pub kick_pressed: bool,
    pub kick_power: f32,
    pub switch_player: bool,
}

impl PlayerInput {
    pub fn new(move_dir: Vec2, sprint: bool, kick_pressed: bool, kick_power: f32, switch_player: bool) -> Self {
        PlayerInput { move_dir, sprint, kick_pressed, kick_power, switch_player }
    }
}
