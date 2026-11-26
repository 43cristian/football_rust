use super::math::{Vec2, Vec3};

pub struct Pitch {
    pub half_width: f32,
    pub half_length: f32
}

impl Pitch {
    pub fn new (half_width: f32, half_length: f32) -> Pitch {
        Pitch {half_width, half_length}
    }
    pub fn standard() -> Pitch {
        Pitch{half_width: 50.0, half_length: 30.0}
    }
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: Vec2,
    pub max_speed: f32
}

impl Player {
    pub fn new(pos: Vec2, vel: Vec2, facing: Vec2, max_speed: f32) -> Player {
        Player{pos, vel, facing, max_speed}
    }

    pub fn standard() -> Player {
        Player{pos: Vec2::zero(), vel: Vec2::zero(), facing: Vec2::zero(), max_speed: 7.0}
    }
}

pub struct Ball {
    pub pos: Vec3,
    pub vel: Vec3,
    pub owner: Option<usize>,
    pub kick_cooldown: f32
}

impl Ball {
    pub fn new(pos: Vec3, vel: Vec3, owner: Option<usize>, kick_cooldown: f32) -> Ball {
        Ball{pos, vel, owner, kick_cooldown}
    }

    pub fn standard() -> Self {
        Ball{pos: Vec3::zero(), vel: Vec3::zero(), owner: None, kick_cooldown: 0.0}
    }
}