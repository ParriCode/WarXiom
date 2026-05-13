use gilrs::{GamepadId, Gilrs};

#[derive(Debug, Clone)]
pub struct ControllerInfo {
    pub id: GamepadId,
    pub name: String,
    pub is_connected: bool,
}

pub fn discover_connected(gilrs: &Gilrs) -> Vec<ControllerInfo> {
    gilrs
        .gamepads()
        .map(|(id, gamepad)| ControllerInfo {
            id,
            name: gamepad.name().to_owned(),
            is_connected: gamepad.is_connected(),
        })
        .collect()
}

pub fn first_connected(gilrs: &Gilrs) -> Option<ControllerInfo> {
    discover_connected(gilrs).into_iter().next()
}
