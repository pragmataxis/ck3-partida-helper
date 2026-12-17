
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorType {
    RGB,
    HSV,
    HSV360,
}

/// Converts three components to a `#RRGGBB` string.
///
/// - RGB: either 0-255 (e.g. `61 109 56`) or 0-1 (e.g. `0.5 0.5 0.1`).
///   If any component is > 1.0 the values are treated as 0-255.
/// - HSV: all components are 0-1 (hue wraps around).
pub fn color_to_hex(a: f32, b: f32, c: f32, kind: ColorType) -> String {
    let (r, g, b) = match kind {
        ColorType::RGB => {
            let scale = if a.max(b).max(c) > 1.0 { 255.0 } else { 1.0 };
            (a / scale, b / scale, c / scale)
        }
        ColorType::HSV => hsv_to_rgb(a, b, c),
        ColorType::HSV360 => hsv_to_rgb(a / 360.0, b / 100.0, c / 100.0),
    };

    format!("#{:02X}{:02X}{:02X}", to_u8(r), to_u8(g), to_u8(b))
}

fn to_u8(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// h, s, v all in 0..=1. Returns r, g, b in 0..=1.
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor();
    let f = h6 - i;

    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    match i as u8 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_0_255() {
        assert_eq!(color_to_hex(61.0, 109.0, 56.0, ColorType::RGB), "#3D6D38");
    }

    #[test]
    fn rgb_0_1() {
        assert_eq!(color_to_hex(1.0, 0.0, 0.5, ColorType::RGB), "#FF0080");
    }

    #[test]
    fn hsv_basic() {
        assert_eq!(color_to_hex(0.0, 1.0, 1.0, ColorType::HSV), "#FF0000");
        assert_eq!(color_to_hex(1.0 / 3.0, 1.0, 1.0, ColorType::HSV), "#00FF00");
    }

    #[test]
    fn hsv360_basic() {
        assert_eq!(color_to_hex(21.0, 74.0, 45.0, ColorType::HSV360), "#733C1E");
        assert_eq!(
            color_to_hex(120.0, 100.0, 100.0, ColorType::HSV360),
            "#00FF00"
        );
    }
}
