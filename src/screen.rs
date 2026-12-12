use crate::game::{contains, V};
use std::io::{self, Write};

#[derive(Clone, Copy, PartialEq, Default)]
pub struct C(pub u8, pub u8, pub u8);
pub const INK: C = C(4, 9, 24);
pub const PANEL: C = C(10, 24, 45);
pub const MUTED: C = C(139, 178, 204);
pub const ICE: C = C(223, 255, 250);
pub const MINT: C = C(39, 254, 203);
pub const BLUE: C = C(60, 167, 254);
pub const LILAC: C = C(170, 115, 255);
pub const PINK: C = C(255, 90, 180);
pub const RED: C = C(255, 87, 94);
pub const GOLD: C = C(255, 206, 81);

impl C {
    fn near(self, other: Self) -> bool {
        self.0.abs_diff(other.0) <= 6
            && self.1.abs_diff(other.1) <= 6
            && self.2.abs_diff(other.2) <= 6
    }

    pub fn mix(self, c: C, t: f32) -> C {
        let t = t.clamp(0., 1.);
        let m = |a: u8, b: u8| (a as f32 * (1. - t) + b as f32 * t).round() as u8;
        C(m(self.0, c.0), m(self.1, c.1), m(self.2, c.2))
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Cell(char, C, C, Option<&'static str>);
pub struct Screen {
    pub w: i32,
    pub h: i32,
    px: Vec<C>,
    letters: Vec<Option<Cell>>,
    prev: Vec<Option<Cell>>,
    remote: bool,
    pub origin: V,
    pub scale: f32,
    offset: (u16, u16),
}
impl Screen {
    pub fn new((cols, rows): (u16, u16)) -> Self {
        let w = cols.min(196);
        let h = rows.min(68);
        let n = usize::from(w * h);
        Self {
            w: w.into(),
            h: h.into(),
            px: vec![INK; 2 * n],
            letters: vec![None; n],
            prev: vec![None; n],
            remote: std::env::var_os("SSH_CONNECTION").is_some(),
            origin: V::default(),
            scale: 1.,
            offset: ((cols - w) / 2, (rows - h) / 2),
        }
    }
    pub fn small(&self) -> bool {
        self.w < 76 || self.h < 23
    }
    pub fn clear(&mut self) {
        self.px.fill(INK);
        self.letters.fill(None);
        self.origin = V::default();
        self.scale = 1.;
    }
    pub fn map(&self, p: V) -> V {
        p * self.scale + self.origin
    }
    /// Evaluate coverage at cell half-height resolution in a bounded rectangle.
    pub fn paint(&mut self, lo: V, hi: V, mut f: impl FnMut(V, C) -> C) {
        let a = self.map(lo);
        let b = self.map(hi);
        for y in (a.1.ceil() as i32).max(0)..=(b.1 as i32).min(2 * self.h - 1) {
            for x in (a.0.ceil() as i32).max(0)..=(b.0 as i32).min(self.w - 1) {
                let p = (V(x as f32, y as f32) - self.origin) * (1. / self.scale);
                let dst = &mut self.px[(x + y * self.w) as usize];
                *dst = f(p, *dst);
            }
        }
    }
    pub fn line(&mut self, a: V, b: V, r: f32, c: C, opacity: f32) {
        let s = self.scale;
        let r = r.max(0.45 / s);
        let pad = r + 0.5 / s;
        let u = (b - a).unit();
        let len = (b - a).len();
        self.paint(
            V(a.0.min(b.0) - pad, a.1.min(b.1) - pad),
            V(a.0.max(b.0) + pad, a.1.max(b.1) + pad),
            |p, bg| {
                let d = p - a;
                let t = (d.0 * u.0 + d.1 * u.1).clamp(0., len);
                let cover = (0.5 + (r - (d - u * t).len()) * s).clamp(0., 1.);
                bg.mix(c, cover * opacity)
            },
        );
    }
    pub fn dot(&mut self, p: V, r: f32, c: C) {
        self.line(p, p, r, c, 1.);
    }
    pub fn glow(&mut self, p: V, r: f32, c: C, light: f32) {
        let d = V(r, r);
        self.paint(p - d, p + d, |q, bg| {
            bg.mix(c, light * (1. - (q - p).len() / r).max(0.).powi(2))
        });
    }
    pub fn ring(&mut self, p: V, r: f32, c: C, opacity: f32) {
        let s = self.scale;
        let d = V(r + 2., r + 2.);
        self.paint(p - d, p + d, |q, bg| {
            bg.mix(c, opacity * (1. - ((q - p).len() - r).abs() * s).max(0.))
        });
    }
    pub fn fill(&mut self, path: &[V], c: C, t: f32) {
        if path.len() < 3 {
            return;
        }
        let mut a = path[0];
        let mut b = a;
        for p in path {
            a = V(a.0.min(p.0), a.1.min(p.1));
            b = V(b.0.max(p.0), b.1.max(p.1));
        }
        self.paint(
            a,
            b,
            |p, bg| if contains(path, p) { bg.mix(c, t) } else { bg },
        );
    }
    pub fn dim(&mut self) {
        for c in &mut self.px {
            *c = c.mix(INK, 0.56);
        }
        self.letters.fill(None);
    }
    pub fn label(&mut self, x: i32, y: i32, line: &str, fg: C, bg: Option<C>) {
        self.text(x, y, line, fg, bg, None);
    }
    pub fn link(&mut self, x: i32, y: i32, url: &'static str, fg: C, bg: C) {
        self.text(x, y, url, fg, Some(bg), Some(url));
    }
    fn text(
        &mut self,
        x: i32,
        y: i32,
        line: &str,
        fg: C,
        bg: Option<C>,
        link: Option<&'static str>,
    ) {
        if y < 0 || y >= self.h {
            return;
        }
        for (x, ch) in (x..self.w).zip(line.chars()) {
            if x < 0 {
                continue;
            }
            let color = bg.unwrap_or_else(|| self.px[(2 * y * self.w + x) as usize].mix(INK, 0.3));
            self.letters[(y * self.w + x) as usize] = Some(Cell(ch, fg, color, link));
        }
    }
    pub fn center(&mut self, y: i32, line: &str, c: C, bg: C) {
        self.label(
            (self.w - line.chars().count() as i32) / 2,
            y,
            line,
            c,
            Some(bg),
        );
    }
    pub fn flush(&mut self, out: &mut impl Write) -> io::Result<()> {
        // Synchronized updates and a cell diff keep moving silk intact over a PTY.
        let mut buf = Vec::new();
        let mut fg: Option<C> = None;
        let mut bg: Option<C> = None;
        let mut link = None;
        write!(buf, "\x1b[?2026h")?;
        for y in 0..self.h {
            let mut jump = true;
            for x in 0..self.w {
                let i = (x + y * self.w) as usize;
                let j = (x + 2 * y * self.w) as usize;
                let mut cell = self.letters[i].unwrap_or(Cell(
                    '▀',
                    self.px[j],
                    self.px[j + self.w as usize],
                    None,
                ));
                let old = self.prev[i];
                if self.remote && self.letters[i].is_none() {
                    // Reuse the last sent pixel, then the terminal's active
                    // colors. Always compare to the original, never round twice.
                    if let Some(Cell('▀', a, b, None)) = old {
                        if cell.1.near(a) && cell.2.near(b) {
                            jump = true;
                            continue;
                        }
                    }
                    cell.1 = fg.filter(|c| c.near(cell.1)).unwrap_or(cell.1);
                    cell.2 = bg.filter(|c| c.near(cell.2)).unwrap_or(cell.2);
                }
                if Some(cell) == old {
                    jump = true;
                    continue;
                }
                self.prev[i] = Some(cell);
                if jump {
                    write!(
                        buf,
                        "\x1b[{};{}H",
                        y + 1 + i32::from(self.offset.1),
                        x + 1 + i32::from(self.offset.0)
                    )?;
                    jump = false;
                }
                let Cell(ch, a, b, target) = cell;
                if link != target {
                    write!(buf, "\x1b]8;;{}\x1b\\", target.unwrap_or(""))?;
                    link = target;
                }
                if fg != Some(a) && bg != Some(b) {
                    write!(
                        buf,
                        "\x1b[38;2;{};{};{};48;2;{};{};{}m",
                        a.0, a.1, a.2, b.0, b.1, b.2
                    )?;
                } else if fg != Some(a) {
                    write!(buf, "\x1b[38;2;{};{};{}m", a.0, a.1, a.2)?;
                } else if bg != Some(b) {
                    write!(buf, "\x1b[48;2;{};{};{}m", b.0, b.1, b.2)?;
                }
                fg = Some(a);
                bg = Some(b);
                write!(buf, "{ch}")?;
            }
        }
        if link.is_some() {
            write!(buf, "\x1b]8;;\x1b\\")?;
        }
        write!(buf, "\x1b[0m\x1b[?2026l")?;
        out.write_all(&buf)?;
        out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_fades_accumulate_against_the_last_transmitted_color() {
        let mut s = Screen::new((2, 1));
        s.remote = true;
        let mut output = Vec::new();
        for n in 0..=30 {
            s.px[1] = C(4 + n, 9, 24);
            s.px[3] = C(4, 9, 24 + n);
            s.flush(&mut output).unwrap();
            let Cell(_, top, bottom, _) = s.prev[1].unwrap();
            assert!(top.0.abs_diff(4 + n) <= 6);
            assert!(bottom.2.abs_diff(24 + n) <= 6);
        }
        let frames = String::from_utf8(output).unwrap();
        assert!(frames.matches('▀').count() < 10);
    }

    #[test]
    fn color_reuse_preserves_text_and_local_pixels() {
        for remote in [false, true] {
            let mut s = Screen::new((3, 1));
            s.remote = remote;
            s.px[1] = C(5, 9, 24);
            s.label(2, 0, "!", C(6, 9, 24), Some(INK));
            let mut output = Vec::new();
            s.flush(&mut output).unwrap();
            let frame = String::from_utf8(output).unwrap();
            assert!(frame.contains("38;2;6;9;24m!"));
            assert_eq!(frame.contains("38;2;5;9;24m"), !remote);
        }
    }

    #[test]
    fn hyperlink_closes_before_plain_text_and_at_frame_end() {
        let url = "https://x.com/fcoury";
        let mut s = Screen::new((30, 1));
        s.link(0, 0, url, MINT, PANEL);
        s.label(url.len() as i32, 0, "!", MINT, Some(PANEL));
        let mut output = vec![];
        s.flush(&mut output).unwrap();
        let frame = String::from_utf8(output).unwrap();
        assert!(frame.contains(&format!("\x1b]8;;{url}\x1b\\")));
        assert!(frame.contains(&format!("{url}\x1b]8;;\x1b\\!")));

        // Only the link changes on this frame.
        s.link(0, 0, url, ICE, PANEL);
        let mut output = vec![];
        s.flush(&mut output).unwrap();
        assert!(String::from_utf8(output)
            .unwrap()
            .contains(&format!("{url}\x1b]8;;\x1b\\\x1b[0m")));
    }
}
