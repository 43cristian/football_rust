use std::ptr::null;
use super::config::PhysicsConfig;
use super::entities::{Ball, KitColors, Pitch, Player, PlayerAppearance, Team, TeamSide};
use super::math::{Vec2, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KickType {
    Pass,
    ThroughBall,
    Cross,
    Shoot,
}

#[derive(Debug, Clone, Copy)]
pub struct InputCommand {
    pub move_dir: Vec2,
    pub sprint: bool,
    pub active_kick: Option<KickType>,
    pub switch_player: bool,
}

pub struct World {
    pitch: Pitch,
    players: Vec<Player>,
    controlled_idx: usize,
    ball: Ball,
    config: PhysicsConfig,
    charging_kick: Option<KickType>,
    charge: f32,
    anim_time: f32,
    switchable: bool,
    home_team: Team,
    away_team: Team,
    home_team_goals: i8,
    away_team_goals: i8,
}

impl World {
    pub fn standard(config: PhysicsConfig) -> Self {
        Self {
            pitch: Pitch::standard(),
            players: vec![
                Player::standard(TeamSide::Home),
                Player::new(
                    Vec2::new(40.0, 5.0),
                    Vec2::zero(),
                    Vec2::new(-1.0, 0.0),
                    10.0,
                    TeamSide::Away,
                    PlayerAppearance::deep_dark()
                ),
                Player::standard(TeamSide::Home),
                Player::standard(TeamSide::Home),
                Player::standard(TeamSide::Away),
                Player::standard(TeamSide::Away),
            ],
            controlled_idx: 0,
            ball: Ball::standard(),
            config,
            charging_kick: None,
            charge: 0.0,
            anim_time: 0.0,
            switchable: false,
            home_team: Team::new(
                TeamSide::Home,
                false,
                KitColors {
                    jersey: [220, 40, 40],
                    shorts: [30, 60, 180],
                    socks: [220, 40, 40],
                },
                "Internacional",
                "INT"
            ),
            away_team: Team::new(
                TeamSide::Away,
                true,
                KitColors {
                    jersey: [13, 128, 191],
                    shorts: [0, 0, 0],
                    socks: [240, 240, 240],
                },
                "Gremio",
                "GRE"
            ),
            home_team_goals: 0,
            away_team_goals: 0,
        }
    }

    pub fn pitch(&self) -> &Pitch {
        &self.pitch
    }

    pub fn players(&self) -> &[Player] {
        &self.players
    }

    pub fn ball(&self) -> &Ball {
        &self.ball
    }

    pub fn controlled_idx(&self) -> usize {
        self.controlled_idx
    }

    pub fn charge_ratio(&self) -> f32 {
        self.charge
    }

    pub fn anim_time(&self) -> f32 {
        self.anim_time
    }



    pub fn team_kit(&self, side: TeamSide) -> KitColors {
        match side {
            TeamSide::Home => self.home_team.kit(),
            TeamSide::Away => self.away_team.kit(),
        }
    }

    pub fn update(&mut self, dt: f32, input: InputCommand) {
        if input.switch_player {
            self.switchable = false;
            self.switch_to_nearest_other_player();
        }

        self.anim_time += dt;
        self.update_players(dt, &input);
        self.ball.tick_cooldown(dt);

        if let Some((kick_type, power)) = self.update_charge(dt, input.active_kick) {
            if self.ball.owner() == Some(self.controlled_idx) {
                self.execute_kick(kick_type, power);
            }
        }

        self.update_ball(dt);
        self.check_bar();
        self.check_goal();
        self.check_boundaries();
        if self.ball.owner() != Some(self.controlled_idx) && self.switchable {
            self.switch_to_nearest_player();
        }
    }

    fn switch_to_nearest_other_player(&mut self) {
        let mut best_dist = f32::MAX;
        let mut switch_to = self.controlled_idx;

        for (i, player) in self.players.iter().enumerate() {
            if i == self.controlled_idx {
                continue;
            }
            let dist = self
                .ball
                .pos()
                .distance(Vec3::new(player.pos().x, player.pos().y, 0.0));
            if dist < best_dist {
                best_dist = dist;
                switch_to = i;
            }
        }

        self.controlled_idx = switch_to;
    }

    fn switch_to_nearest_player(&mut self) {
        let mut best_dist = f32::MAX;
        let mut switch_to = self.controlled_idx;

        for (i, player) in self.players.iter().enumerate() {
            let dist = self
                .ball
                .pos()
                .distance(Vec3::new(player.pos().x, player.pos().y, 0.0));
            if dist < best_dist {
                best_dist = dist;
                switch_to = i;
            }
        }

        self.controlled_idx = switch_to;
    }

    fn update_players(&mut self, dt: f32, input: &InputCommand) {
        let has_input = input.move_dir.length_squared() > self.config.dir_epsilon;

        for (i, player) in self.players.iter_mut().enumerate() {
            let move_dir = if i == self.controlled_idx && has_input {
                Some(input.move_dir)
            } else {
                None
            };
            player.step_movement(dt, move_dir, input.sprint, &self.config);
        }
    }

    fn update_charge(&mut self, dt: f32, active_kick: Option<KickType>) -> Option<(KickType, f32)> {
        if let Some(kick_type) = active_kick {
            if self.charging_kick.is_none() {
                self.charging_kick = Some(kick_type);
                self.charge = 0.0;
            }
            self.charge = (self.charge + dt * self.config.charge_rate).min(1.0);
            None
        } else if let Some(kick_type) = self.charging_kick.take() {
            let power = self.charge;
            self.charge = 0.0;
            Some((kick_type, power))
        } else {
            None
        }
    }

    fn update_ball(&mut self, dt: f32) {
        match self.ball.owner() {
            Some(idx) => {
                self.ball
                    .follow_owner(&self.players[idx], self.config.dribble_offset);
                self.controlled_idx = idx;
            }
            None => {
                self.ball.step_physics(dt, &self.config);

                if self.ball.can_be_picked_up(self.config.pickup_max_height) {
                    let ball_xy = Vec2::new(self.ball.pos().x, self.ball.pos().y);
                    for (i, player) in self.players.iter().enumerate() {
                        if ball_xy.distance(player.pos()) < self.config.pickup_radius {
                            self.ball.set_owner(i);
                            self.switchable = false;
                            break;
                        }
                    }
                }
            }
        }
    }

    fn execute_kick(&mut self, kick_type: KickType, power: f32) {
        let dir = self.players[self.controlled_idx].facing();
        match kick_type {
            KickType::Pass => {
                self.ball.pass(dir, power, &self.config);
                self.switchable = true;
            }
            KickType::ThroughBall => {
                self.ball.pass(dir, power, &self.config);
                self.switchable = true;
            }
            KickType::Shoot => {
                self.ball.shoot(dir, power, &self.config);
                self.switchable = true;
            }
            KickType::Cross => {
                self.ball.cross(dir, power, &self.config);
                self.switchable = true;
            }
        }
    }

    fn check_goal(&mut self) -> bool {
        if self.pitch.is_goal(self.ball.pos()) {
            if self.ball.pos().x > 0.0 && self.home_team.left_size {
                self.home_team_goals += 1;
            }

            if self.ball.pos().x < 0.0 && self.home_team.left_size {
                self.away_team_goals += 1;
            }

            if self.ball.pos().x > 0.0 && !self.home_team.left_size {
                self.away_team_goals += 1;
            }

            if self.ball.pos().x < 0.0 && !self.home_team.left_size {
                self.home_team_goals += 1;
            }

            self.ball.reset();
            return true;
        }
        false
    }

    fn check_boundaries(&mut self) {
        if self.pitch.is_out_throw_in(&self.ball.pos(), 5.0) {
            self.ball.throw_in(&self.pitch);
        }

        if self.pitch.is_out_goal_kick(&self.ball.pos(), 5.0) {
            self.ball.goal_kick(&self.pitch);
        }
    }

    fn check_bar(&mut self) {
        if self.pitch.hit_bar(&self.ball.pos(), self.config.bar_thickness) {
            self.ball.bounce();
        }
    }

    pub fn config(&self) -> PhysicsConfig {
        self.config
    }

    pub fn charging_kick(&self) -> Option<KickType> {
        self.charging_kick
    }

    pub fn charge(&self) -> f32 {
        self.charge
    }

    pub fn switchable(&self) -> bool {
        self.switchable
    }

    pub fn home_team(&self) -> &Team {
        &self.home_team
    }

    pub fn away_team(&self) -> &Team {
        &self.away_team
    }

    pub fn home_team_goals(&self) -> i8 {
        self.home_team_goals
    }

    pub fn away_team_goals(&self) -> i8 {
        self.away_team_goals
    }
}