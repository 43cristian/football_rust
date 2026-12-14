pub mod clock;
mod gamepad;
pub use gamepad::GamepadPoller;
use std::collections::{HashMap, HashSet};
use crate::game::math::Vec2;
use crate::game::world::{KickType, InputCommand};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    W,
    A,
    S,
    D,
    Up,
    Down,
    Left,
    Right,
    Space,
    ShiftLeft,
    Q,
    E,
    J,
    K,
    L,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Sprint,
    Pass,
    Shoot,
    Cross,
    ThroughBall,
    SwitchPlayer,
}

#[derive(Debug, Clone)]
pub struct KeyBindings {
    map: HashMap<Key, Action>,
}

impl Default for KeyBindings {
    fn default() -> Self {
        let mut map = HashMap::new();
        map.insert(Key::W, Action::MoveUp);
        map.insert(Key::Up, Action::MoveUp);
        map.insert(Key::S, Action::MoveDown);
        map.insert(Key::Down, Action::MoveDown);
        map.insert(Key::A, Action::MoveLeft);
        map.insert(Key::Left, Action::MoveLeft);
        map.insert(Key::D, Action::MoveRight);
        map.insert(Key::Right, Action::MoveRight);
        map.insert(Key::ShiftLeft, Action::Sprint);
        map.insert(Key::E, Action::Pass);
        map.insert(Key::J, Action::Shoot);
        map.insert(Key::K, Action::Cross);
        map.insert(Key::Q, Action::SwitchPlayer);
        map.insert(Key::L, Action::ThroughBall);
        Self { map }
    }
}

impl KeyBindings {
    pub fn bind(&mut self, key: Key, action: Action) {
        self.map.insert(key, action);
    }

    pub fn resolve(&self, key: Key) -> Option<Action> {
        self.map.get(&key).copied()
    }
}

const STICK_DEADZONE: f32 = 0.2;
pub struct InputController {
    bindings: KeyBindings,
    held_actions: HashSet<Action>,
    triggered_actions: HashSet<Action>,
    analog_move: Vec2,
}

impl InputController {
    pub fn new(bindings: KeyBindings) -> Self {
        Self {
            bindings,
            held_actions: HashSet::new(),
            triggered_actions: HashSet::new(),
            analog_move: Vec2::zero(),
        }
    }

    pub fn press(&mut self, key: Key, is_repeat: bool) {
        if let Some(action) = self.bindings.resolve(key) {
            self.held_actions.insert(action);
            if !is_repeat {
                self.triggered_actions.insert(action);
            }
        }
    }

    pub fn release(&mut self, key: Key) {
        if let Some(action) = self.bindings.resolve(key) {
            self.held_actions.remove(&action);
        }
    }

    pub fn press_action(&mut self, action: Action, is_repeat: bool) {
        self.held_actions.insert(action);
        if !is_repeat {
            self.triggered_actions.insert(action);
        }
    }

    pub fn release_action(&mut self, action: Action) {
        self.held_actions.remove(&action);
    }

    pub fn set_analog_x(&mut self, value: f32) {
        self.analog_move.x = if value.abs() < STICK_DEADZONE { 0.0 } else { value };
    }

    pub fn set_analog_y(&mut self, value: f32) {
        self.analog_move.y = if value.abs() < STICK_DEADZONE { 0.0 } else { value };
    }

    pub fn clear(&mut self) {
        self.held_actions.clear();
        self.triggered_actions.clear();
        self.analog_move = Vec2::zero();
    }

    pub fn sample_command(&mut self) -> InputCommand {
        let mut move_dir = Vec2::zero();
        if self.held_actions.contains(&Action::MoveUp) { move_dir.y += 1.0; }
        if self.held_actions.contains(&Action::MoveDown) { move_dir.y -= 1.0; }
        if self.held_actions.contains(&Action::MoveLeft) { move_dir.x -= 1.0; }
        if self.held_actions.contains(&Action::MoveRight) { move_dir.x += 1.0; }

        if self.analog_move.x != 0.0 || self.analog_move.y != 0.0 {
            move_dir = self.analog_move;
        }

        let active_kick = if self.held_actions.contains(&Action::Shoot) {
            Some(KickType::Shoot)
        } else if self.held_actions.contains(&Action::Cross) {
            Some(KickType::Cross)
        } else if self.held_actions.contains(&Action::ThroughBall) {
            Some(KickType::ThroughBall)
        } else if self.held_actions.contains(&Action::Pass) {
            Some(KickType::Pass)
        } else {
            None
        };

        let cmd = InputCommand {
            move_dir,
            sprint: self.held_actions.contains(&Action::Sprint),
            active_kick,
            switch_player: self.triggered_actions.contains(&Action::SwitchPlayer),
        };

        self.triggered_actions.clear();
        cmd
    }
}