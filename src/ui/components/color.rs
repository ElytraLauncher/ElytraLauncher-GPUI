//! 工具页颜色色块。

use gpui_kit::*;

use crate::ui::ds::tone::Tone;
use crate::ui::theme::*;

/// RGB(0..255) → HSV(0..1)。
pub(crate) fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        (((g - b) / delta).rem_euclid(6.0)) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue.clamp(0.0, 1.0), saturation, max)
}

/// HSV(0..1) → RGB(0..255)。
pub(crate) fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> (u8, u8, u8) {
    let hue = hue.rem_euclid(1.0) * 6.0;
    let sector = hue.floor() as i32;
    let fraction = hue - hue.floor();
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let (r, g, b) = match sector {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

/// 把取色器内的鼠标位置归一化到 0..1，兼容窗口逻辑坐标与高 DPI 物理坐标。
pub(crate) fn picker_fraction(
    bounds: Bounds<Pixels>,
    position: Point<Pixels>,
    scale: f32,
) -> Option<(f32, f32)> {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    if width <= 0.0 || height <= 0.0 {
        // 弹层刚挂载时 bounds 可能还是零；此时绝不能把颜色钳到左上角。
        return None;
    }
    let origin_x = f32::from(bounds.origin.x);
    let origin_y = f32::from(bounds.origin.y);
    let x = f32::from(position.x);
    let y = f32::from(position.y);
    let scale = scale.max(f32::EPSILON);
    let candidates = [
        (origin_x, origin_y, width, height),
        (
            origin_x / scale,
            origin_y / scale,
            width / scale,
            height / scale,
        ),
        (0.0, 0.0, width, height),
    ];
    let (ox, oy, w, h) = candidates
        .iter()
        .copied()
        .find(|(ox, oy, w, h)| x >= *ox && x <= *ox + *w && y >= *oy && y <= *oy + *h)
        .unwrap_or(candidates[0]);
    Some((
        ((x - ox) / w).clamp(0.0, 1.0),
        ((y - oy) / h).clamp(0.0, 1.0),
    ))
}

/// 固定尺寸色块；调用方继续挂 `.on_click(...)`。
pub(crate) fn color_swatch(
    id: impl Into<SharedString>,
    color: u32,
    active: bool,
    size: f32,
    cx: &App,
) -> Stateful<Div> {
    let border = if active {
        Tone::Brand.color(cx)
    } else {
        Tone::Neutral.color(cx)
    };
    let mut swatch = div()
        .id(id.into())
        .size(px(size))
        .rounded(px(radius::XXS))
        .bg(rgba(color))
        .border_color(rgba(border))
        .cursor_pointer();
    swatch = if active {
        swatch.border_2()
    } else {
        swatch.border_1()
    };
    swatch
}

#[cfg(test)]
mod tests {
    use super::{hsv_to_rgb, picker_fraction, rgb_to_hsv};
    use gpui_kit::{Bounds, point, px, size};

    #[test]
    fn hsv_round_trip_preserves_primary_colors() {
        for rgb in [
            (255, 0, 0),
            (0, 255, 0),
            (0, 0, 255),
            (255, 255, 255),
            (0, 0, 0),
            (128, 64, 32),
        ] {
            let (h, s, v) = rgb_to_hsv(rgb.0, rgb.1, rgb.2);
            assert_eq!(hsv_to_rgb(h, s, v), rgb);
        }
    }

    #[test]
    fn picker_fraction_rejects_empty_bounds_and_clamps() {
        assert_eq!(
            picker_fraction(Bounds::default(), point(px(0.), px(0.)), 1.0),
            None
        );
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(100.), px(50.)));
        assert_eq!(
            picker_fraction(bounds, point(px(10.), px(20.)), 1.0),
            Some((0.0, 0.0))
        );
        assert_eq!(
            picker_fraction(bounds, point(px(999.), px(999.)), 1.0),
            Some((1.0, 1.0))
        );
    }
}
