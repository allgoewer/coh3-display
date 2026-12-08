//! The app's icon, drawn in code: the display itself, a dark panel with a yellow line above
//! blue ones. The exe's icon (`examples/make_icon.rs`) and the tray icon share the drawing.
//! The tray icon can carry a yellow warning triangle in its corner when an update is out.

type Rgb = [u8; 3];

const FRAME: Rgb = [0x5c, 0x66, 0x72];
const PANEL: Rgb = [0x1b, 0x20, 0x26];
/// The two colours of the real OLED: its top rows are yellow, the rest is blue.
const YELLOW: Rgb = [0xf2, 0xc2, 0x30];
const BLUE: Rgb = [0x4c, 0xc2, 0xff];
/// The lines of a display that is not showing anything.
const UNLIT: Rgb = [0x4a, 0x52, 0x5c];

/// A rectangle with rounded corners, in a 64-unit square with the origin at the top left.
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
}

impl Rect {
    fn contains(&self, px: f32, py: f32) -> bool {
        // Distance to the rectangle that is left when the corner radius is taken off.
        let dx = ((px - (self.x + self.w / 2.0)).abs() - (self.w / 2.0 - self.r)).max(0.0);
        let dy = ((py - (self.y + self.h / 2.0)).abs() - (self.h / 2.0 - self.r)).max(0.0);
        dx * dx + dy * dy <= self.r * self.r
    }
}

/// A triangle given by its corners, in the same 64-unit square.
struct Triangle([(f32, f32); 3]);

impl Triangle {
    fn contains(&self, px: f32, py: f32) -> bool {
        let [a, b, c] = self.0;
        // Which side of an edge the point is on; inside means the same side of all three.
        let side = |(x0, y0): (f32, f32), (x1, y1): (f32, f32)| (x1 - x0) * (py - y0) - (y1 - y0) * (px - x0);
        let (ab, bc, ca) = (side(a, b), side(b, c), side(c, a));
        (ab >= 0.0 && bc >= 0.0 && ca >= 0.0) || (ab <= 0.0 && bc <= 0.0 && ca <= 0.0)
    }
}

enum Shape {
    Rect(Rect),
    Triangle(Triangle),
}

impl Shape {
    fn contains(&self, px: f32, py: f32) -> bool {
        match self {
            Shape::Rect(rect) => rect.contains(px, py),
            Shape::Triangle(triangle) => triangle.contains(px, py),
        }
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Shape {
    Shape::Rect(Rect { x, y, w, h, r })
}

/// A yellow warning triangle with an exclamation mark in the bottom-right corner, ringed in
/// the panel's dark so it stands out from the frame and from any taskbar.
fn warning(size: u32) -> Vec<(Shape, Rgb)> {
    // Only a few pixels across: a bigger triangle that reaches the bottom edge.
    let small = size < 24;
    let (apex, base, half) = if small { (24.0, 64.0, 20.0) } else { (28.0, 62.0, 18.0) };
    let ring = 4.0;
    // The exclamation mark: its edges on whole pixels, so it stays sharp.
    let snap = |v: f32| (v * size as f32 / 64.0).round() * 64.0 / size as f32;
    let (left, right) = (snap(43.5), snap(48.5).max(snap(43.5) + 64.0 / size as f32));
    let mark = |top: f32, bottom: f32| {
        let (top, bottom) = (snap(top), snap(bottom));
        rect(left, top, right - left, bottom - top, 0.0)
    };
    let (bar, dot) = if small { ((36.0, 48.0), (52.0, 56.0)) } else { ((37.0, 52.0), (55.0, 60.0)) };
    vec![
        (
            Shape::Triangle(Triangle([(46.0, apex - ring * 1.2), (46.0 - half - ring, base + ring), (46.0 + half + ring, base + ring)])),
            PANEL,
        ),
        (Shape::Triangle(Triangle([(46.0, apex), (46.0 - half, base), (46.0 + half, base)])), YELLOW),
        (mark(bar.0, bar.1), PANEL),
        (mark(dot.0, dot.1), PANEL),
    ]
}

/// The drawing, back to front. `small` is a plainer version that survives 16 pixels.
fn layers(small: bool, lit: bool) -> Vec<(Shape, Rgb)> {
    let (top, rest) = if lit { (YELLOW, BLUE) } else { (UNLIT, UNLIT) };
    let border = if small { 3.5 } else { 1.5 };
    let mut layers = vec![
        (rect(4.0, 8.0, 56.0, 48.0, 9.0), FRAME),
        (rect(4.0 + border, 8.0 + border, 56.0 - 2.0 * border, 48.0 - 2.0 * border, 9.0 - border), PANEL),
    ];
    if small {
        layers.extend([
            (rect(12.0, 16.0, 40.0, 8.0, 0.0), top),
            (rect(12.0, 28.0, 40.0, 8.0, 0.0), rest),
            (rect(12.0, 40.0, 24.0, 8.0, 0.0), rest),
        ]);
    } else {
        layers.extend([
            (rect(12.0, 16.0, 30.0, 7.0, 2.0), top),
            (rect(46.0, 17.5, 6.0, 4.0, 1.0), top),
            (rect(12.0, 28.0, 40.0, 7.0, 2.0), rest),
            (rect(12.0, 40.0, 26.0, 7.0, 2.0), rest),
        ]);
    }
    layers
}

/// Samples per pixel along each axis; what smooths the edges.
const SAMPLES: u32 = 4;

/// The icon at `size` x `size` pixels as RGBA rows, top to bottom. `lit` is the look for
/// "a display is showing the match"; otherwise its lines are grey. `warning` adds the
/// triangle that says a newer version is out.
pub fn render(size: u32, lit: bool, warning: bool) -> Vec<u8> {
    let small = size < 24;
    let mut layers = layers(small, lit);
    if warning {
        layers.extend(self::warning(size));
    }
    let unit = 64.0 / (size * SAMPLES) as f32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0u32; 3];
            let mut hits = 0;
            for sample in 0..SAMPLES * SAMPLES {
                let px = ((x * SAMPLES + sample % SAMPLES) as f32 + 0.5) * unit;
                let py = ((y * SAMPLES + sample / SAMPLES) as f32 + 0.5) * unit;
                if let Some((_, colour)) = layers.iter().rev().find(|(shape, _)| shape.contains(px, py)) {
                    for (total, channel) in sum.iter_mut().zip(colour) {
                        *total += u32::from(*channel);
                    }
                    hits += 1;
                }
            }
            let colour = sum.map(|total| (total / hits.max(1)) as u8);
            rgba.extend_from_slice(&colour);
            rgba.push((hits * 255 / (SAMPLES * SAMPLES)) as u8);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alpha(rgba: &[u8]) -> Vec<u8> {
        rgba.as_chunks::<4>().0.iter().map(|pixel| pixel[3]).collect()
    }

    #[test]
    fn fills_the_middle_and_leaves_the_corners_clear() {
        for size in [16u32, 32, 256] {
            let rgba = render(size, true, false);
            assert_eq!(rgba.len(), (size * size * 4) as usize);
            let alpha = alpha(&rgba);
            assert_eq!(alpha[0], 0, "at {size}");
            assert_eq!(alpha[(size * size - 1) as usize], 0, "at {size}");
            assert_eq!(alpha[(size / 2 * size + size / 2) as usize], 255, "at {size}");
        }
    }

    #[test]
    fn an_unlit_display_has_the_same_shape_in_grey() {
        for size in [16, 48] {
            let (lit, unlit) = (render(size, true, false), render(size, false, false));
            assert_ne!(lit, unlit, "at {size}");
            assert_eq!(alpha(&lit), alpha(&unlit), "at {size}");
        }
        // The top line is the yellow one.
        let lit = render(64, true, false);
        let pixel = (19 * 64 + 20) * 4;
        assert_eq!(lit[pixel..pixel + 3], YELLOW);
    }

    #[test]
    fn a_warning_marks_only_the_bottom_right_corner() {
        for size in [16u32, 20, 24, 32, 64] {
            for lit in [true, false] {
                let (plain, marked) = (render(size, lit, false), render(size, lit, true));
                assert_ne!(plain, marked, "at {size}");
                let half = (size / 2) as usize;
                for y in 0..half {
                    let row = y * size as usize * 4;
                    assert_eq!(plain[row..row + half * 4], marked[row..row + half * 4], "at {size}, row {y}");
                }
            }
        }
        let marked = render(64, false, true);
        let pixel = |x: usize, y: usize| marked[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4].to_vec();
        // Beside the exclamation mark the triangle is yellow; the mark itself is dark.
        assert_eq!(pixel(38, 56), [YELLOW[0], YELLOW[1], YELLOW[2], 255]);
        assert_eq!(pixel(46, 44), [PANEL[0], PANEL[1], PANEL[2], 255]);
        assert_eq!(pixel(46, 57), [PANEL[0], PANEL[1], PANEL[2], 255]);
    }
}
