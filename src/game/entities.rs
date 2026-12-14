use super::config::PhysicsConfig;
use super::math::{Vec2, Vec3};

pub struct Pitch {
    half_width: f32,
    half_length: f32,
    goal_height: f32,
    goal_half_width: f32,
    box_width: f32,
    half_box_length: f32,
}

impl Pitch {
    pub fn standard() -> Self {
        Self {
            half_width: 50.0,
            half_length: 30.0,
            goal_height: 3.0,
            goal_half_width: 3.5,
            box_width: 16.0,
            half_box_length: 15.0,
        }
    }

    pub fn half_width(&self) -> f32 {
        self.half_width
    }

    pub fn half_length(&self) -> f32 {
        self.half_length
    }

    pub fn goal_height(&self) -> f32 {
        self.goal_height
    }

    pub fn goal_half_width(&self) -> f32 {
        self.goal_half_width
    }

    pub fn box_width(&self) -> f32 {
        self.box_width
    }

    pub fn half_box_length(&self) -> f32 {
        self.half_box_length
    }

    pub(super) fn is_out_of_bounds(&self, pos: Vec3, margin: f32) -> bool {
        pos.x.abs() > self.half_width + margin || pos.y.abs() > self.half_length + margin
    }

    pub(super) fn is_out_throw_in(&self, pos: &Vec3, margin: f32) -> bool {
        pos.y.abs() > self.half_length + margin
    }

    pub(super) fn is_out_goal_kick(&self, pos: &Vec3, margin: f32) -> bool {
        pos.x.abs() > self.half_width + margin
    }

    pub(super) fn is_goal(&self, pos: Vec3) -> bool {
        pos.x.abs() > self.half_width
            && pos.y.abs() < self.goal_half_width
            && pos.z.abs() < self.goal_height
    }

    pub(super) fn hit_bar(&self, pos: &Vec3, bar_thickness: f32) -> bool {
        let hit_radius = bar_thickness * 0.5 + 0.11;
        let dx = pos.x.abs() - self.half_width;

        if dx.abs() > hit_radius {
            return false;
        }

        let dy_post = pos.y.abs() - self.goal_half_width;
        let dist_to_post = (dx * dx + dy_post * dy_post).sqrt();
        if dist_to_post <= hit_radius && pos.z <= self.goal_height + hit_radius {
            return true;
        }

        let dz_crossbar = pos.z - self.goal_height;
        let dist_to_crossbar = (dx * dx + dz_crossbar * dz_crossbar).sqrt();
        if dist_to_crossbar <= hit_radius && pos.y.abs() <= self.goal_half_width + hit_radius {
            return true;
        }

        false
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TeamSide {
    Home,
    Away,
}

#[derive(Clone, Copy)]
pub struct KitColors {
    pub jersey: [u8; 3],
    pub shorts: [u8; 3],
    pub socks: [u8; 3],
}

impl KitColors {
    pub fn jersey(&self) -> [u8; 3] {
        self.jersey
    }

    pub fn shorts(&self) -> [u8; 3] {
        self.shorts
    }

    pub fn socks(&self) -> [u8; 3] {
        self.socks
    }
}

pub struct Team {
    pub side: TeamSide,
    pub kit: KitColors,
    pub left_size: bool,
    pub name: String,
    pub short_name: String,
}

impl Team {
    pub fn new(side: TeamSide, left_size: bool, kit: KitColors, name: impl Into<String>, short_name: impl Into<String>,) -> Self {
        Self { side, kit, left_size, name: name.into(), short_name: short_name.into() }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn short_name(&self) -> &str {
        &self.short_name
    }

    pub fn kit(&self) -> KitColors {
        self.kit
    }
}

#[derive(Clone, Copy)]
pub struct PlayerAppearance {
    pub skin: [u8; 3],
    pub hair: [u8; 3],
    pub boots: [u8; 3],
}

impl PlayerAppearance {
    pub fn new(skin: [u8; 3], hair: [u8; 3], boots: [u8; 3]) -> Self {
        Self { skin, hair, boots }
    }

    pub fn light_blonde() -> Self {
        Self {
            skin: [245, 200, 168],
            hair: [224, 184, 86],
            boots: [240, 240, 245],
        }
    }

    pub fn light_brown() -> Self {
        Self {
            skin: [232, 162, 122],
            hair: [74, 48, 32],
            boots: [44, 44, 52],
        }
    }

    pub fn olive_black() -> Self {
        Self {
            skin: [198, 134, 92],
            hair: [28, 24, 22],
            boots: [230, 55, 55],
        }
    }

    pub fn tan_ginger() -> Self {
        Self {
            skin: [225, 168, 128],
            hair: [176, 68, 32],
            boots: [45, 195, 95],
        }
    }

    pub fn dark_fade() -> Self {
        Self {
            skin: [115, 72, 48],
            hair: [22, 20, 20],
            boots: [250, 205, 45],
        }
    }

    pub fn deep_dark() -> Self {
        Self {
            skin: [76, 46, 32],
            hair: [18, 16, 16],
            boots: [55, 165, 245],
        }
    }

    pub fn from_seed(seed: usize) -> Self {
        match seed % 6 {
            0 => Self::light_blonde(),
            1 => Self::light_brown(),
            2 => Self::olive_black(),
            3 => Self::tan_ginger(),
            4 => Self::dark_fade(),
            _ => Self::deep_dark(),
        }
    }
}

impl Default for PlayerAppearance {
    fn default() -> Self {
        Self::light_brown()
    }
}
pub struct Player {
    pos: Vec2,
    vel: Vec2,
    facing: Vec2,
    max_speed: f32,
    team: TeamSide,
    appearance: PlayerAppearance,
}

impl Player {
    pub fn new(pos: Vec2, vel: Vec2, facing: Vec2, max_speed: f32, team: TeamSide, appearance: PlayerAppearance) -> Self {
        Self {
            pos,
            vel,
            facing,
            max_speed,
            team,
            appearance,
        }
    }

    pub fn standard(team: TeamSide) -> Self {
        Self {
            pos: Vec2::zero(),
            vel: Vec2::zero(),
            facing: Vec2::zero(),
            max_speed: 4.0,
            team,
            appearance: PlayerAppearance::default(),
        }
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    pub fn facing(&self) -> Vec2 {
        self.facing
    }

    pub fn appearance(&self) -> PlayerAppearance {
        self.appearance
    }

    pub fn team(&self) -> TeamSide {
        self.team
    }

    pub(super) fn step_movement(
        &mut self,
        dt: f32,
        move_dir: Option<Vec2>,
        sprint: bool,
        cfg: &PhysicsConfig,
    ) {
        let (target_vel, rate) = match move_dir {
            Some(dir) => {
                let speed = if sprint {
                    self.max_speed * cfg.sprint_multiplier
                } else {
                    self.max_speed
                };
                let norm = dir.normalize();
                self.facing = norm;
                (norm.scale(speed), cfg.player_accel_rate)
            }
            None => (Vec2::zero(), cfg.player_decel_rate),
        };

        let accel = (rate * dt).min(1.0);
        self.vel = self.vel.lerp(target_vel, accel);
        self.pos = self.pos.add(self.vel.scale(dt));
    }
}

pub struct Ball {
    pos: Vec3,
    vel: Vec3,
    owner: Option<usize>,
    kick_cooldown: f32,
}

impl Ball {
    pub fn standard() -> Self {
        Self {
            pos: Vec3::zero(),
            vel: Vec3::zero(),
            owner: None,
            kick_cooldown: 0.0,
        }
    }

    pub fn pos(&self) -> Vec3 {
        self.pos
    }

    pub fn owner(&self) -> Option<usize> {
        self.owner
    }

    pub(super) fn tick_cooldown(&mut self, dt: f32) {
        self.kick_cooldown = (self.kick_cooldown - dt).max(0.0);
    }

    pub(super) fn can_be_picked_up(&self, max_height: f32) -> bool {
        self.kick_cooldown <= 0.0 && self.pos.z <= max_height
    }

    pub(super) fn pass(&mut self, dir: Vec2, power: f32, cfg: &PhysicsConfig) {
        self.owner = None;
        self.kick_cooldown = cfg.kick_cooldown_time;
        let speed = cfg.pass_base_speed * power * cfg.pass_power_speed_scale;
        let vz = cfg.pass_base_vz + power * cfg.pass_power_vz_scale;
        self.vel = Vec3::new(dir.x * speed, dir.y * speed, vz);
    }

    pub(super) fn shoot(&mut self, dir: Vec2, power: f32, cfg: &PhysicsConfig) {
        self.owner = None;
        self.kick_cooldown = cfg.kick_cooldown_time;
        let speed = cfg.shoot_base_speed * power * cfg.shoot_power_speed_scale;
        let vz =
            cfg.shoot_base_vz + power.powf(cfg.shoot_power_exponent) * cfg.shoot_power_vz_scale;
        self.vel = Vec3::new(dir.x * speed, dir.y * speed, vz);
    }

    pub(super) fn cross(&mut self, dir: Vec2, power: f32, cfg: &PhysicsConfig) {
        self.owner = None;
        self.kick_cooldown = cfg.kick_cooldown_time;
        let speed = cfg.cross_base_speed * power * cfg.cross_power_speed_scale;
        let vz = cfg.cross_base_vz + power * cfg.cross_power_vz_scale;
        self.vel = Vec3::new(dir.x * speed, dir.y * speed, vz);
    }

    pub(super) fn follow_owner(&mut self, player: &Player, offset: f32) {
        let f = player.facing();
        let dir8 = if f.length_squared() > 0.0001 {
            let step = std::f32::consts::FRAC_PI_4;
            let angle = (f.y.atan2(f.x) / step).round() * step;
            Vec2::new(angle.cos(), angle.sin())
        } else {
            Vec2::new(1.0, 0.0)
        };

        let xy = player.pos().add(dir8.scale(offset));
        self.pos = Vec3::new(xy.x, xy.y, 0.0);
        self.vel = Vec3::zero();
    }

    pub(super) fn set_owner(&mut self, idx: usize) {
        self.owner = Some(idx);
    }

    pub(super) fn reset(&mut self) {
        self.owner = None;
        self.pos = Vec3::zero();
        self.vel = Vec3::zero();
    }

    pub(super) fn throw_in(&mut self, pitch: &Pitch) {
        if self.pos.y > 0.0 {
            self.pos.y = pitch.half_length();
        } else {
            self.pos.y = -pitch.half_length();
        }

        self.vel = Vec3::zero();
        self.owner = None;
    }

    pub(super) fn goal_kick(&mut self, pitch: &Pitch) {
        if self.pos.x > 0.0 {
            self.pos.x = pitch.half_length();
        } else {
            self.pos.x = -pitch.half_length();
        }

        self.pos.y = 0.0;
        self.vel = Vec3::zero();
        self.owner = None;
    }

    pub(super) fn bounce(&mut self) {
        self.vel.x *= -0.8;
    }

    pub(super) fn step_physics(&mut self, dt: f32, cfg: &PhysicsConfig) {
        self.pos = self.pos.add(self.vel.scale(dt));
        self.vel.z -= cfg.gravity * dt;

        if self.pos.z <= 0.0 {
            self.pos.z = 0.0;

            if self.vel.z <= cfg.min_bounce_vz {
                self.vel.z = -self.vel.z * cfg.bounce_restitution;
                self.vel.x *= cfg.bounce_slowing;
                self.vel.y *= cfg.bounce_slowing;
            } else {
                self.vel.z = 0.0;
            }

            if self.vel.z == 0.0 {
                let speed_xy = (self.vel.x * self.vel.x + self.vel.y * self.vel.y).sqrt();
                let new_speed = (speed_xy - cfg.grass_friction * dt).max(0.0);

                if new_speed <= cfg.min_ball_vel {
                    self.vel.x = 0.0;
                    self.vel.y = 0.0;
                } else {
                    let ratio = new_speed / speed_xy;
                    self.vel.x *= ratio;
                    self.vel.y *= ratio;
                }
            }
        } else {
            let air_drag = (1.0 - cfg.air_drag * dt).max(0.0);
            self.vel.x *= air_drag;
            self.vel.y *= air_drag;
        }
    }


}