use rune::{Color, color::hex};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

pub const ACCENT: &str = "#38bdf8";
pub const ACCENT_HOT: &str = "#7dd3fc";
pub const DARK_BG: &str = "#05070b";
pub const DARK_FG: &str = "#f5f7fb";
pub const LIGHT_BG: &str = "#f7f9fc";
pub const LIGHT_FG: &str = "#111827";

fn color(value: &str, fallback: Color) -> Color {
    hex(value).unwrap_or(fallback)
}

pub fn eye_kit(dark: bool) -> Kit {
    let (bg, fg) = if dark {
        (DARK_BG, DARK_FG)
    } else {
        (LIGHT_BG, LIGHT_FG)
    };
    Kit::from_palette_focus(
        PaletteSeed {
            bg: color(bg, Color::BLACK),
            fg: color(fg, Color::WHITE),
            accent: color(ACCENT, Color::WHITE),
        },
        PaletteFocus::Accent,
    )
}

pub fn accent() -> Color {
    color(ACCENT, Color::WHITE)
}

pub fn accent_hot() -> Color {
    color(ACCENT_HOT, Color::WHITE)
}

pub fn success() -> Color {
    color("#34d399", Color::WHITE)
}

pub fn danger() -> Color {
    color("#fb7185", Color::WHITE)
}

pub fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
