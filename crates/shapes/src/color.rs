//! Colours: the accent taken from the wallpaper and the palettes built from it.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub const fn rgb(hex: u32) -> Color {
    Color { r: ((hex >> 16) & 255) as f32 / 255.0, g: ((hex >> 8) & 255) as f32 / 255.0, b: (hex & 255) as f32 / 255.0, a: 1.0 }
}

impl Color {
    pub const WHITE: Color = rgb(0xffffff);
    pub const BLACK: Color = rgb(0);
    pub const fn alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }
    pub fn mix(self, o: Color, t: f32) -> Color {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Color { r: m(self.r, o.r), g: m(self.g, o.g), b: m(self.b, o.b), a: m(self.a, o.a) }
    }
    pub fn luminance(self) -> f32 {
        let f = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }
    pub fn contrast(self, o: Color) -> f32 {
        let (a, b) = (self.luminance(), o.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    /// Black or white, whichever can be read on this colour.
    pub fn ink(self) -> Color {
        if self.contrast(rgb(0x101014)) >= self.contrast(Color::WHITE) {
            rgb(0x101014)
        } else {
            Color::WHITE
        }
    }
    /// The same colour, moved towards black or white no further than it takes to be read on `back`.
    pub fn clear_on(self, back: Color, least: f32) -> Color {
        let end = if back.contrast(Color::BLACK) >= back.contrast(Color::WHITE) { Color::BLACK } else { Color::WHITE };
        // The way it will be written down, or rounding could take it below again.
        (0..=20).filter_map(|i| Color::parse(&self.mix(end, i as f32 / 20.0).hex())).find(|c| c.contrast(back) >= least).unwrap_or(end)
    }
    pub fn hsl(self) -> (f32, f32, f32) {
        let (mx, mn) = (self.r.max(self.g).max(self.b), self.r.min(self.g).min(self.b));
        let (l, d) = ((mx + mn) / 2.0, mx - mn);
        if d < 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
        let h = if mx == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0)
        } else if mx == self.g {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        (h * 60.0, s.min(1.0), l)
    }
    pub fn from_hsl(h: f32, s: f32, l: f32) -> Color {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let hp = h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = l - c / 2.0;
        Color { r: r + m, g: g + m, b: b + m, a: 1.0 }
    }
    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `rgb(47, 124, 246)`.
    pub fn css_rgb(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("rgb({}, {}, {})", q(self.r), q(self.g), q(self.b))
    }
    /// As style sheets write it: `hsl(217, 92%, 57%)`.
    pub fn css_hsl(self) -> String {
        let (h, s, l) = self.hsl();
        // A hue of 359.6 is a red again.
        format!("hsl({}, {}%, {}%)", h.round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
    }
    pub fn parse(s: &str) -> Option<Color> {
        let h = s.trim().trim_start_matches('#');
        (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok()).flatten().map(rgb)
    }
}

/// The hue covering the most of an image, weighted towards colours that read as colours.
/// `None` for a grey image.
pub fn accent(rgba: &[u8]) -> Option<Color> {
    let mut w = [0f32; 36];
    let mut sum = [(0f32, 0f32, 0f32); 36];
    let mut n = 0f32;
    for p in rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128) {
        let c = Color { r: p[0] as f32 / 255.0, g: p[1] as f32 / 255.0, b: p[2] as f32 / 255.0, a: 1.0 };
        let (h, s, l) = c.hsl();
        n += 1.0;
        let k = s * (1.0 - (2.0 * l - 1.0).abs()).powf(0.7);
        if k < 0.06 {
            continue;
        }
        let i = (h / 10.0) as usize % 36;
        w[i] += k;
        sum[i].0 += c.r * k;
        sum[i].1 += c.g * k;
        sum[i].2 += c.b * k;
    }
    let smooth = |i: usize| w[i] + 0.6 * (w[(i + 1) % 36] + w[(i + 35) % 36]);
    let i = (0..36).max_by(|&a, &b| smooth(a).total_cmp(&smooth(b)))?;
    if w[i] < n * 0.004 || w[i] == 0.0 {
        return None;
    }
    let c = Color { r: sum[i].0 / w[i], g: sum[i].1 / w[i], b: sum[i].2 / w[i], a: 1.0 };
    Some(vivid(c))
}

/// Same hue, in the range where it works as an accent on dark and light glass.
pub fn vivid(c: Color) -> Color {
    let (h, s, l) = c.hsl();
    readable(Color::from_hsl(h, s.clamp(0.55, 0.85), l.clamp(0.58, 0.68)))
}
/// Same colour, only lighter where it would be lost on dark glass. A grey one stays grey.
pub fn readable(mut out: Color) -> Color {
    // Blues and violets look darker than their lightness says.
    for _ in 0..16 {
        if out.contrast(rgb(0x131318)) >= 5.0 {
            break;
        }
        out = out.mix(Color::WHITE, 0.08);
    }
    out
}

/// The colours of a contrast theme of Windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contrast {
    pub window: Color,
    pub text: Color,
    pub highlight: Color,
    pub highlight_text: Color,
    pub link: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub text: Color,
    pub dim: Color,
    pub faint: Color,
    pub card: Color,
    /// Buttons and the empty part of sliders, rings and switches.
    pub track: Color,
    /// What fields and pickers sit in, and what lies on top there: the chosen item.
    pub well: Color,
    pub raised: Color,
    /// Under the pointer.
    pub glow: Color,
    pub line: Color,
    pub accent: Color,
    pub on_accent: Color,
    /// Glass tint, top and bottom.
    pub tint: (Color, Color),
    /// The opaque fallback when Windows' transparency effects are off.
    pub solid: Color,
    /// The box one searches in, if somebody chose a colour for it.
    pub search: Option<Color>,
    pub search_text: Option<Color>,
    pub caret: Option<Color>,
    /// The border of the glass, top and bottom.
    pub rim: (Color, Color),
    /// Set in a contrast theme: shapes get this outline, because a faint fill does not show them there.
    pub edge: Option<Color>,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
}

impl Palette {
    pub fn new(dark: bool, accent: Color, strength: f32) -> Self {
        let (h, _, _) = accent.hsl();
        let strength = strength.clamp(0.0, 0.95);
        let on_accent = accent.ink();
        if dark {
            let base = Color::from_hsl(h, 0.16, 0.075);
            let deep = Color::from_hsl(h, 0.20, 0.055);
            Self {
                dark,
                text: rgb(0xf6f6f8),
                dim: Color::WHITE.alpha(0.66),
                faint: Color::WHITE.alpha(0.48),
                card: Color::WHITE.alpha(0.065),
                track: Color::WHITE.alpha(0.12),
                well: Color::WHITE.alpha(0.065),
                raised: Color::WHITE.alpha(0.17),
                glow: Color::WHITE.alpha(0.065),
                line: Color::WHITE.alpha(0.09),
                accent,
                on_accent,
                tint: (base.alpha(strength), deep.alpha((strength + 0.08).min(0.97))),
                solid: Color::from_hsl(h, 0.10, 0.09),
                search: None,
                search_text: None,
                caret: None,
                rim: (Color::WHITE.alpha(0.16), Color::WHITE.alpha(0.048)),
                edge: None,
                good: rgb(0x4ade80),
                warn: rgb(0xfbbf24),
                bad: rgb(0xf87171),
            }
        } else {
            // White glass needs more body than black, or a dark wallpaper makes it look dirty.
            let strength = 1.0 - (1.0 - strength) * 0.62;
            let base = Color::from_hsl(h, 0.30, 0.97);
            let mut accent = accent;
            while accent.contrast(Color::WHITE) < 4.5 {
                accent = accent.mix(Color::BLACK, 0.06);
            }
            Self {
                dark,
                text: rgb(0x16161a),
                dim: Color::BLACK.alpha(0.68),
                faint: Color::BLACK.alpha(0.56),
                card: Color::WHITE.alpha(0.46),
                track: Color::BLACK.alpha(0.08),
                well: Color::BLACK.alpha(0.055),
                raised: Color::WHITE.alpha(0.88),
                glow: Color::BLACK.alpha(0.045),
                line: Color::BLACK.alpha(0.08),
                accent,
                on_accent: Color::WHITE,
                tint: (base.alpha(strength), base.mix(Color::from_hsl(h, 0.35, 0.9), 0.6).alpha((strength + 0.06).min(0.97))),
                solid: Color::from_hsl(h, 0.16, 0.95),
                search: None,
                search_text: None,
                caret: None,
                rim: (Color::WHITE.alpha(0.7), Color::WHITE.alpha(0.21)),
                edge: None,
                good: rgb(0x16a34a),
                warn: rgb(0xb45309),
                bad: rgb(0xdc2626),
            }
        }
    }
    /// Only the colours of the theme, and nothing that lets the desktop shine through.
    pub fn contrast(c: Contrast) -> Self {
        // People can put together themes of their own, also ones where the highlight is lost on the background.
        let (accent, on_accent) = if c.highlight.contrast(c.window) >= 3.0 { (c.highlight, c.highlight_text) } else { (c.text, c.window) };
        let warn = if c.link.contrast(c.window) >= 4.5 { c.link } else { c.text };
        Self {
            dark: c.window.luminance() < c.text.luminance(),
            text: c.text,
            dim: c.text,
            faint: c.text,
            card: c.window,
            track: c.window.mix(c.text, 0.25),
            well: c.window,
            raised: c.window,
            glow: accent.alpha(0.3),
            line: c.text,
            accent,
            on_accent,
            tint: (c.window, c.window),
            solid: c.window,
            search: None,
            search_text: None,
            caret: None,
            rim: (c.text, c.text),
            edge: Some(c.text),
            good: c.text,
            warn,
            bad: warn,
        }
    }
    /// With colours somebody chose, exactly as they are.
    pub fn own(mut self, accent: Option<Color>, background: Option<Color>, text: Option<Color>) -> Self {
        if let Some(c) = accent {
            (self.accent, self.on_accent) = (c, c.ink());
        }
        if let Some(c) = background {
            (self.solid, self.tint) = (c, (c.alpha(self.tint.0.a), c.alpha(self.tint.1.a)));
        }
        if let Some(c) = text {
            (self.text, self.dim, self.faint) = (c, c.alpha(self.dim.a), c.alpha(self.faint.a));
        }
        self
    }
    /// The glass of the Dock of macOS, dark or light as this is. Everything on it stays as it is.
    pub fn dock(mut self) -> Self {
        let (glass, line) = if self.dark { (rgb(0x1e1e20).alpha(0.6), 0.22) } else { (rgb(0xf6f6f6).alpha(0.5), 0.5) };
        (self.tint, self.rim) = ((glass, glass), (Color::WHITE.alpha(line), Color::WHITE.alpha(line * 0.6)));
        self
    }
    /// For what lies on `back`: text and accent, unless they would be lost there.
    pub fn on(mut self, back: Color) -> Self {
        if self.text.contrast(back) < 4.5 {
            self = self.own(None, None, Some(back.ink()));
        }
        if self.accent.contrast(back) < 2.0 {
            self.accent = back.ink();
        }
        self
    }
    /// The box one searches in, while one does.
    pub fn search_box(&self) -> Color {
        self.search.unwrap_or(self.solid.mix(self.raised.alpha(1.0), self.raised.a))
    }
    /// For what lies in that box. A text colour somebody chose is used as it is, for the hint and the icon as well.
    pub fn searching(self) -> Self {
        let mut p = self.search.map_or(self, |c| self.on(c));
        if let Some(c) = self.search_text {
            (p.text, p.dim, p.faint) = (c, c, c);
        }
        p
    }
    /// The blinking line in a field.
    pub fn caret(&self) -> Color {
        self.caret.unwrap_or(self.accent)
    }
    pub fn search_hard_to_read(&self) -> bool {
        let (p, back) = (self.searching(), self.search_box());
        p.text.contrast(back) < 4.5 || p.caret().contrast(back) < 2.0
    }
    /// Text or accent is lost on the background.
    pub fn hard_to_read(&self) -> bool {
        self.text.contrast(self.solid) < 4.5 || self.accent.contrast(self.solid) < 3.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn written_for_style_sheets() {
        for (c, in_rgb, in_hsl) in [(0x2f7cf6, "rgb(47, 124, 246)", "hsl(217, 92%, 57%)"), (0xffffff, "rgb(255, 255, 255)", "hsl(0, 0%, 100%)"), (0xff0001, "rgb(255, 0, 1)", "hsl(0, 100%, 50%)")] {
            assert_eq!((rgb(c).css_rgb().as_str(), rgb(c).css_hsl().as_str()), (in_rgb, in_hsl));
        }
    }
    #[test]
    fn hsl_round_trip() {
        for c in [0x336699, 0xffcc00, 0x10ff80, 0x7f7f7f, 0xd76689] {
            let (h, s, l) = rgb(c).hsl();
            assert_eq!(Color::from_hsl(h, s, l).hex(), rgb(c).hex());
        }
    }
    #[test]
    fn a_dull_colour_becomes_readable_and_keeps_its_hue() {
        let c = readable(rgb(0x7b797d));
        assert!(c.contrast(rgb(0x131318)) >= 5.0);
        assert!(c.hsl().1 < 0.1, "grey stays grey");
        assert!(readable(Color::BLACK).contrast(rgb(0x131318)) >= 5.0);
        assert_eq!(readable(Color::WHITE), Color::WHITE);
    }
    #[test]
    fn accent_follows_the_image() {
        let img = |hex: u32, n: usize| [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255].repeat(n);
        let mut px = img(0x808080, 600);
        px.extend(img(0xd05070, 300));
        px.extend(img(0x3060c0, 100));
        let (h, ..) = accent(&px).unwrap().hsl();
        assert!(!(20.0..=330.0).contains(&h), "{h}");
        assert_eq!(accent(&img(0x404040, 100)), None);
        assert_eq!(accent(&[]), None);
    }
    /// WCAG AA for small text, on panels without glass and on what lies on them. On glass the wallpaper has a say too.
    #[test]
    fn small_grey_text_is_readable() {
        for h in (0..360).step_by(15) {
            for dark in [true, false] {
                let p = Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.4)), 0.7);
                let on = |c: Color, below: Color| below.mix(c.alpha(1.0), c.a);
                for below in [p.solid, on(p.card, p.solid), on(p.well, p.solid)] {
                    let (dim, faint) = (on(p.dim, below).contrast(below), on(p.faint, below).contrast(below));
                    assert!(faint >= 4.5, "hue {h} dark {dark}: {faint}");
                    assert!(dim >= faint * 1.4, "the two greys can be told apart: {dim} {faint}");
                }
            }
        }
    }
    #[test]
    fn a_contrast_theme_stays_readable() {
        let theme = |[window, text, highlight, highlight_text, link]: [u32; 5]| Contrast {
            window: rgb(window),
            text: rgb(text),
            highlight: rgb(highlight),
            highlight_text: rgb(highlight_text),
            link: rgb(link),
        };
        // The four that come with Windows 11.
        for t in [
            [0x2d3236, 0xffffff, 0xa1bfde, 0x212d3b, 0x70ebde],
            [0x000000, 0xffffff, 0xd6b4fd, 0x2b2b2b, 0x8080ff],
            [0x202020, 0xffffff, 0x8ee3f0, 0x263b50, 0x75e9fc],
            [0xfffaef, 0x3d3d3d, 0x903909, 0xfff5e3, 0x1c5e75],
        ] {
            let p = Palette::contrast(theme(t));
            assert_eq!((p.text, p.solid, p.accent), (rgb(t[1]), rgb(t[0]), rgb(t[2])), "colours of the theme, not ours");
            for ink in [p.text, p.dim, p.faint, p.good, p.warn, p.bad] {
                assert!(ink.contrast(p.solid) >= 4.5, "{t:x?}: {}", ink.contrast(p.solid));
            }
            assert!(p.text.contrast(p.track) >= 4.5 && p.on_accent.contrast(p.accent) >= 4.5, "{t:x?}");
            assert!([p.tint.0, p.tint.1, p.rim.0, p.rim.1, p.card, p.track].iter().all(|c| c.a == 1.0), "nothing shines through");
        }
        // One made by hand, with a highlight and links nobody could see.
        let p = Palette::contrast(theme([0x000000, 0xffffff, 0x101010, 0x202020, 0x000033]));
        assert_eq!((p.accent, p.on_accent, p.warn), (Color::WHITE, Color::BLACK, Color::WHITE));
    }
    #[test]
    fn text_is_readable_on_every_accent() {
        for h in (0..360).step_by(15) {
            for dark in [true, false] {
                let p = Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.4)), 0.7);
                assert!(p.text.contrast(p.solid) > 7.0);
                assert!(p.on_accent.contrast(p.accent) > 3.0, "hue {h} dark {dark}: {}", p.on_accent.contrast(p.accent));
            }
        }
    }
    #[test]
    fn chosen_colours_are_used_as_they_are() {
        let (a, b, t) = (rgb(0xffff00), rgb(0x203040), rgb(0xffe0c0));
        for dark in [true, false] {
            let p = Palette::new(dark, a, 0.7).own(Some(a), Some(b), Some(t));
            assert_eq!((p.accent, p.solid, p.text), (a, b, t));
            assert_eq!([p.tint.0, p.tint.1].map(|c| c.alpha(1.0)), [b, b]);
            assert_eq!([p.dim, p.faint].map(|c| c.alpha(1.0)), [t, t]);
            // How much shows through is still up to the tint.
            assert_eq!(p.tint.0.a, Palette::new(dark, a, 0.7).tint.0.a);
            assert!(p.on_accent.contrast(a) > 4.5);
            assert_eq!(Palette::new(dark, a, 0.7).own(None, None, None), Palette::new(dark, a, 0.7));
        }
    }
    #[test]
    fn nothing_is_lost_in_a_box_of_any_colour() {
        let p = Palette::new(true, rgb(0xfb923c), 0.7);
        assert_eq!(p.on(rgb(0x202020)), p);
        for back in [0xffffff, 0x000000, 0xfb923c, 0x808080, 0xffff00, 0x0000ff] {
            let q = p.on(rgb(back));
            assert!(q.text.contrast(rgb(back)) >= 4.5 && q.accent.contrast(rgb(back)) >= 2.0, "{back:06x}");
            assert_eq!(q.faint.a, p.faint.a);
        }
    }
    #[test]
    fn the_text_one_searches_with_has_its_own_colour() {
        let mut p = Palette::new(true, rgb(0xfb923c), 0.7);
        assert_eq!(p.searching(), p);
        p.search_text = Some(rgb(0x00ff00));
        let q = p.searching();
        // The hint and the magnifier too, not only what is typed.
        assert_eq!([q.text, q.dim, q.faint], [rgb(0x00ff00); 3]);
        assert_eq!(p.text, rgb(0xf6f6f8));
        assert!(!p.search_hard_to_read());
        // Kept even where it is lost; that is only said.
        p.search = Some(rgb(0x00ee00));
        assert_eq!(p.searching().text, rgb(0x00ff00));
        assert!(p.search_hard_to_read());
        p.search_text = None;
        assert!(!p.search_hard_to_read());
    }
    #[test]
    fn the_caret_follows_the_accent_until_it_has_a_colour() {
        let mut p = Palette::new(true, rgb(0xfb923c), 0.7);
        assert_eq!(p.caret(), rgb(0xfb923c));
        (p.search, p.caret) = (Some(rgb(0x000000)), Some(rgb(0x00ff00)));
        assert_eq!((p.caret(), p.searching().caret(), p.accent), (rgb(0x00ff00), rgb(0x00ff00), rgb(0xfb923c)));
        assert!(!p.search_hard_to_read());
        p.caret = Some(rgb(0x080808));
        assert!(p.search_hard_to_read(), "lost in the box");
    }
    #[test]
    fn tells_when_colours_cannot_be_read() {
        let p = |accent, back, text| Palette::new(true, rgb(accent), 0.7).own(Some(rgb(accent)), Some(rgb(back)), Some(rgb(text))).hard_to_read();
        assert!(!p(0xfb923c, 0x101014, 0xffffff));
        assert!(p(0xfb923c, 0xffffff, 0xeeeeee));
        assert!(p(0x111111, 0x101014, 0xffffff));
        for dark in [true, false] {
            for h in (0..360).step_by(15) {
                assert!(!Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.4)), 0.7).hard_to_read(), "hue {h} dark {dark}");
            }
        }
    }
}
