#![allow(dead_code)]

pub const DICE_ICON: &str = "\u{edec}";
pub const TOOL_ICON: &str = "\u{e20f}";
pub const BANK_ICON: &str = "\u{f0070}";
pub const ATTACK_ICON: &str = "\u{f071}";
pub const REINFORCE_ICON: &str = "\u{f0e7}";

pub fn dice_number(num: u8) -> &'static str {
    match num {
        1 => "\u{f01ca}",
        2 => "\u{f01cb}",
        3 => "\u{f01cc}",
        4 => "\u{f01cd}",
        5 => "\u{f01ce}",
        6 => "\u{f01cf}",
        _ => "?",
    }
}
