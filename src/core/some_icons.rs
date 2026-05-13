const DICE_ICON : &str = "\u{edec}";

fn dice_numbers(num: u32) -> String {
    match num {
        1 => "\u{f01ca}".to_string(),
        2 => "\u{f02ca}".to_string(),
        3 => "\u{f03ca}".to_string(),
        4 => "\u{f04ca}".to_string(),
        5 => "\u{f05ca}".to_string(),
        6 => "\u{f06ca}".to_string(),
        _ => "?".to_string(),
    }
}