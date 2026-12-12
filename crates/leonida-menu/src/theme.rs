//! The menu's look in one place: colours, sizes, fonts and the key-repeat timings.
//!
//! [`Theme::CURRENT`] is Pixel's Afterimage look (`design/ui-v0.3.md`). The painter and the
//! input repeat read from here and should not hard-code a second copy.

use std::time::Duration;

/// Straight RGBA.
pub type Colour = [u8; 4];

/// How much motion the painter plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Full,
    Reduced,
    Off,
}

impl Motion {
    pub const LABELS: [&'static str; 3] = ["Full", "Reduced", "Off"];

    pub fn from_index(i: usize) -> Motion {
        match i {
            1 => Motion::Reduced,
            2 => Motion::Off,
            _ => Motion::Full,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Motion::Full => 0,
            Motion::Reduced => 1,
            Motion::Off => 2,
        }
    }

    /// Animations are skipped (state changes instantly).
    pub fn skip(self) -> bool {
        !matches!(self, Motion::Full)
    }
}

/// One look: everything the painter and the input repeat use that a design spec would change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Inset from the picture's top and the chosen side, at a 1080-line picture, in pixels.
    pub margin: f32,
    pub width: f32,
    pub height: f32,
    pub header: f32,
    pub tabs: f32,
    pub section: f32,
    pub row: f32,
    pub footer: f32,
    pub hint: f32,
    pub radius_panel: f32,
    pub radius_plate: f32,
    pub radius_field: f32,
    pub title_px: f32,
    pub body_px: f32,
    pub help_px: f32,
    pub caption_px: f32,
    pub help_lines: usize,
    pub ink_top: Colour,
    pub ink_bot: Colour,
    pub head_top: Colour,
    pub head_bot: Colour,
    pub ink_deep: Colour,
    pub raised: Colour,
    pub edge: Colour,
    pub stroke: Colour,
    pub bone: Colour,
    pub white: Colour,
    pub mist: Colour,
    pub placeholder: Colour,
    pub fog: Colour,
    pub ecto: Colour,
    pub on_ecto: Colour,
    pub sodium: Colour,
    pub signal: Colour,
    pub off_track: Colour,
    pub knob: Colour,
    pub track: Colour,
    pub shadow: Colour,
    pub ring: Colour,
    /// Held this long, a key starts repeating, then at `key_rate`, and faster still once held
    /// `key_fast_after`.
    pub key_delay: Duration,
    pub key_rate: Duration,
    pub key_fast_after: Duration,
    pub key_fast_rate: Duration,
    /// A second open or close this soon after one is a bounce.
    pub toggle_gap: Duration,
}

impl Theme {
    /// Pixel's Afterimage look (`design/ui-v0.3.md`).
    pub const GHOST: Theme = Theme {
        margin: 40.0,
        width: 480.0,
        height: 692.0,
        header: 64.0,
        tabs: 52.0,
        section: 36.0,
        row: 40.0,
        footer: 64.0,
        hint: 36.0,
        radius_panel: 14.0,
        radius_plate: 8.0,
        radius_field: 10.0,
        title_px: 30.0,
        body_px: 22.0,
        help_px: 20.0,
        caption_px: 18.0,
        help_lines: 2,
        ink_top: [13, 21, 32, 230],
        ink_bot: [8, 13, 20, 230],
        head_top: [18, 32, 51, 240],
        head_bot: [11, 19, 32, 240],
        ink_deep: [7, 12, 19, 240],
        raised: [18, 27, 40, 255],
        edge: [43, 58, 79, 230],
        stroke: [110, 131, 157, 255],
        bone: [232, 240, 248, 255],
        white: [255, 255, 255, 255],
        mist: [168, 184, 202, 255],
        placeholder: [143, 161, 182, 255],
        fog: [132, 151, 173, 255],
        ecto: [111, 242, 222, 255],
        on_ecto: [4, 18, 15, 255],
        sodium: [255, 184, 77, 255],
        signal: [255, 107, 122, 255],
        off_track: [51, 68, 91, 255],
        knob: [197, 210, 224, 255],
        track: [92, 114, 141, 255],
        shadow: [0, 0, 0, 153],
        ring: [0, 0, 0, 89],
        key_delay: Duration::from_millis(320),
        key_rate: Duration::from_millis(75),
        key_fast_after: Duration::from_millis(1600),
        key_fast_rate: Duration::from_millis(35),
        toggle_gap: Duration::from_millis(200),
    };

    /// The look shipping now.
    pub const CURRENT: Theme = Theme::GHOST;
}

/// `colour` with its alpha multiplied by `alpha` (0-1).
pub fn fade(colour: Colour, alpha: f32) -> Colour {
    let a = (colour[3] as f32 * alpha).round().clamp(0.0, 255.0) as u8;
    [colour[0], colour[1], colour[2], a]
}

/// Pad face-button colours (A, B, X, Y).
pub const PAD_A: Colour = [123, 216, 143, 255];
pub const PAD_B: Colour = [255, 138, 138, 255];
pub const PAD_X: Colour = [125, 183, 255, 255];
pub const PAD_Y: Colour = [255, 214, 107, 255];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipping_look_is_afterimage() {
        let t = Theme::CURRENT;
        assert_eq!(t.width, 480.0);
        assert_eq!(t.row, 40.0);
        assert_eq!(t.margin, 40.0);
        assert_eq!(t.ecto, [111, 242, 222, 255]);
        assert_eq!(t.sodium, [255, 184, 77, 255]);
        assert_eq!(t.body_px, 22.0);
        assert_eq!(t.key_delay, Duration::from_millis(320));
    }
}
