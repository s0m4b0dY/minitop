// ─────────────────────────────────────
// Terminal escape sequences
// ─────────────────────────────────────


pub const CLEAR_SCREEN: &str = "\x1b[2J";
pub const CLEAR_EVERYTHING_AFTER_CURSOR: &str = "\x1b[K";
pub const TOP_LEFT_CORNER: &str = "\x1b[H";

pub const RESET: &str = "\x1b[0m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const RED: &str = "\x1b[31m";
pub const WHITE: &str = "\x1b[37m";
pub const BLUE: &str = "\x1b[34m";

#[macro_export]
macro_rules! tprintln {
    () => {
        print!("{}\r\n", CLEAR_EVERYTHING_AFTER_CURSOR)
    };
    ($($arg:tt)*) => {
        print!(
            "{}{}\r\n",
            format_args!($($arg)*),
            CLEAR_EVERYTHING_AFTER_CURSOR
        )
    };
}

pub fn clear_screen() {
    print!("{}", CLEAR_SCREEN);
}

pub fn move_to_top_left_corner() {
    print!("{}", TOP_LEFT_CORNER);
}
