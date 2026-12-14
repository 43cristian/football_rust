use gilrs::{Axis, Button, Event, EventType, Gilrs};
use super::{Action, InputController};

pub struct GamepadPoller {
    gilrs: Option<Gilrs>,
}

impl GamepadPoller {
    pub fn new() -> GamepadPoller {
        Self {
            gilrs: Gilrs::new().ok(),
        }
    }

    pub fn poll(&mut self, controller: &mut InputController) {
        let Some(gilrs) = &mut self.gilrs else { return };

        while let Some(Event {event, .. }) = gilrs.next_event() {
            match event {
                EventType::AxisChanged(Axis::LeftStickX, val, _) => {
                    controller.set_analog_x(val);
                }

                EventType::AxisChanged(Axis::LeftStickY, val, _) => {
                    controller.set_analog_y(val);
                }

                EventType::ButtonPressed(btn, _) => {
                    if let Some(action) = Self::map_button(btn) {
                        controller.press_action(action, false);
                    }
                }
                EventType::ButtonReleased(btn, _) => {
                    if let Some(action) = Self::map_button(btn) {
                        controller.release_action(action);
                    }
                }
                EventType::ButtonChanged(Button::RightTrigger2, val, _) => {
                    if val > 0.25 {
                        controller.press_action(Action::Sprint, true);
                    } else {
                        controller.release_action(Action::Sprint);
                    }
                }
                _ => {}
            }
        }
    }

    fn map_button(btn: Button) -> Option<Action> {
        match btn {
            Button::South => Some(Action::Pass),
            Button::East => Some(Action::Shoot),
            Button::North => Some(Action::ThroughBall),
            Button::West => Some(Action::Cross),
            Button::RightTrigger2 => Some(Action::Sprint),
            Button::LeftTrigger => Some(Action::SwitchPlayer),
            Button::DPadUp => Some(Action::MoveUp),
            Button::DPadDown => Some(Action::MoveDown),
            Button::DPadLeft => Some(Action::MoveLeft),
            Button::DPadRight => Some(Action::MoveRight),
            _ => None,
        }
    }
}