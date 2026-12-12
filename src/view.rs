use crate::{game::*, screen::*, App};
use std::f32::consts::{PI, TAU};

pub fn draw(s: &mut Screen, a: &App) {
    s.clear();
    if s.small() {
        s.center(s.h / 2, "Enlarge to 76 × 23   Q quit", ICE, INK);
        return;
    }
    let d = if a.title { 0 } else { a.game.depth };
    let tint = [BLUE, MINT, LILAC, BLUE, PINK][d];
    water(s, tint, a.time);
    s.scale =
        ((s.w - 3) as f32 / WIDTH).min((2 * s.h - if a.title { 2 } else { 10 }) as f32 / HEIGHT);
    s.origin = V(
        (s.w as f32 - WIDTH * s.scale) * 0.5,
        (2. * s.h as f32 - HEIGHT * s.scale) * 0.5,
    );
    reef(s, d, tint);
    if a.title {
        title(s, a);
        return;
    }
    arena(s, a, tint);
    hud(s, a);
    if a.paused {
        pause(s, a);
    } else if !a.effects.iter().any(|(e, t, _)| {
        matches!(e, Event::Finish)
            && *t
                < if a.game.phase == Phase::Won {
                    0.94
                } else {
                    0.52
                }
    }) {
        match a.game.phase {
            Phase::Draft => draft(s, a),
            Phase::Dead | Phase::Won => end(s, a),
            _ => (),
        }
    }
}

fn water(s: &mut Screen, tint: C, t: f32) {
    let (w, h) = (s.w as f32, s.h as f32 * 2.);
    s.paint(V::default(), V(w, h), |p, _| {
        let u = p.0 / w + 0.26 * p.1 / h;
        let ray = (u * 51.).sin() * (u * 17.).sin();
        let light = (1. - p.1 / h) * (0.17 + 0.058 * ray) + 0.01;
        INK.mix(tint, light)
    });
    let mut r = Rng(35);
    for _ in 0..(w * h / 70.) as usize {
        let x = r.roll() * w;
        let y = (r.roll() * h - t * (0.4 + r.roll())).rem_euclid(h);
        let c = tint.mix(ICE, r.roll());
        s.line(V(x, y), V(x, y), 0.53, c, 0.18 + 0.12 * (t + x).sin());
    }
}

// Distant slopes and branching sea fans frame the arena without
// competing with the silhouettes of nearby creatures.
fn reef(s: &mut Screen, d: usize, tint: C) {
    let mut rng = Rng(132 + d as u64 * 128);
    for layer in 0..2 {
        for side in [1., -1.] {
            let mut edge = if side > 0. { 0. } else { WIDTH };
            let mut y = 24. + rng.roll() * 9. + layer as f32 * 4.;
            let tone = INK.mix(tint, if layer == 0 { 0.115 } else { 0.06 });
            for i in 0..8 {
                let next = edge + side * (2. + 5. * rng.roll());
                let rise = rng.roll() * 6. - 0.7;
                let outer = if i == 0 { edge - 300. * side } else { edge };
                s.paint(
                    V(outer.min(next), y - 1.),
                    V(outer.max(next), 200.),
                    |p, bg| {
                        let top = y + rise * ((p.0 - edge) / (next - edge)).max(0.);
                        if p.1 >= top {
                            tone.mix(INK, 0.035 * (p.1 - top))
                        } else {
                            bg
                        }
                    },
                );
                if i < 5 && rng.roll() > 0.37 {
                    let base = V(edge, y + 0.65);
                    for j in -2..=2 {
                        let tip = base + V(j as f32 * (0.7 + rng.roll()), -2. - rng.roll() * 5.);
                        let fork = base + (tip - base) * 0.55 + V(0.35, 0.);
                        s.line(base, fork, 0.44, tone, 1.);
                        s.line(fork, tip, 0.34, tone, 1.);
                        if layer == 0 {
                            s.dot(tip, 0.38, tone.mix(MINT, 0.1));
                        }
                    }
                }
                edge = next;
                y += rise;
            }
        }
    }
}

// The mantle is an elliptical dome with translucent ribs. Each oral arm
// follows a separate current, sharing the movement of the bell at the root.
fn jelly(s: &mut Screen, mut p: V, r: f32, t: f32, hue: C) {
    p.1 += (t * 1.35).sin() * r * 0.15;
    let wide = r * (1. + 0.06 * (t * 1.35).cos());
    s.glow(p, r * 2.1, hue, 0.5);
    for j in 0..13 {
        let k = j as f32;
        let bright = j % 3 == 1;
        let mut prev = p + V((k - 6.) * wide * 0.14, 0.);
        for i in 1..=28 {
            let u = i as f32 / 28.;
            let y = u * (1.7 + 0.65 * (k * 3.6).sin());
            let wave = (y * 4. - t + k * 0.5).sin() * 0.19;
            let dx = (k - 6.) * 0.14 * (1. - u * 0.35)
                + y * (wave - 0.24)
                + 0.07 * (y * 15. + k + t).sin();
            let q = p + V(dx * wide, y * r);
            let c = if bright {
                PINK.mix(LILAC, u)
            } else {
                hue.mix(BLUE, u)
            };
            s.line(
                prev,
                q,
                r * if bright { 0.054 } else { 0.016 },
                c,
                0.74 - u * 0.55,
            );
            if bright && (i + j) % 6 == 0 {
                s.dot(q, r * 0.046, c.mix(ICE, 0.56));
            }
            prev = q;
        }
    }
    let scale = s.scale;
    s.paint(
        p - V(wide + 2., r + 2.),
        p + V(wide + 2., 0.36 * r + 2.),
        |v, bg| {
            let x = (v.0 - p.0) / wide;
            let y = (v.1 - p.1) / r;
            let dist = V(x, if y < 0. { y * 1.14 } else { y * 3.3 }).len();
            let edge = ((1. - dist) * r * scale + 0.5).clamp(0., 1.);
            let ribs = (x.atan2((1. - dist * dist).max(0.).sqrt()) * 16.)
                .cos()
                .max(0.)
                .powi(4);
            let rim = (1. - (dist - 0.94).abs() * 7.).max(0.);
            let core = (1. - V(x, y * 1.9).len()).max(0.);
            let color = BLUE
                .mix(hue, 0.22 + ribs * 0.5 + rim * 0.4)
                .mix(PINK, core * 1.5)
                .mix(ICE, rim * 0.76 + ribs * 0.36 + core.powi(4));
            bg.mix(color, edge * (0.57 + 0.43 * rim + core * 0.65))
        },
    );
    for i in 0..13 {
        let x = (i as f32 - 6.) * 0.15;
        let q = p + V(x * wide, r * (0.23 * (1. - x * x).sqrt()));
        s.dot(q, r * 0.055, ICE);
    }
}

fn logo(s: &mut Screen, p: V) {
    let letters = [
        [15, 24, 24, 14, 3, 3, 30],
        [31, 4, 4, 4, 4, 4, 31],
        [24, 24, 24, 24, 24, 24, 31],
        [25, 26, 28, 24, 28, 26, 25],
        [17, 17, 17, 21, 21, 31, 10],
        [14, 19, 19, 31, 19, 19, 19],
        [25, 26, 28, 24, 28, 26, 25],
        [31, 24, 24, 30, 24, 24, 31],
    ];
    let step = (s.scale * 5.).round().max(5.) / 5.;
    let base = s.map(p);
    let origin = s.origin;
    let scale = s.scale;
    s.scale = 1.;
    s.origin = V::default();
    let pitch = (5. * step + 1.).max(6. * scale);
    for (j, glyph) in letters.iter().enumerate() {
        for (y, row) in glyph.iter().enumerate() {
            for x in 0..5 {
                if row & (16 >> x) == 0 {
                    continue;
                }
                let pixel = |x: i32, y: usize| {
                    V(
                        (base.0 + j as f32 * pitch).round() + (x as f32 * step).round(),
                        base.1.round() + (y as f32 * step).round(),
                    )
                };
                let pos = pixel(x, y);
                let end = pixel(x + 1, y + 1) - V(1., 1.);
                let tint = if j < 4 { ICE } else { MINT };
                let col = if y < 3 {
                    tint.mix(ICE, 0.35)
                } else {
                    tint.mix(BLUE, (y - 3) as f32 * 0.18)
                };
                s.paint(pos + V(0., 1.), end + V(0., 1.), |_, _| C(13, 81, 115));
                s.paint(pos, end, |_, _| col);
            }
        }
    }
    s.scale = scale;
    s.origin = origin;
}
fn credit(s: &mut Screen, x: Option<i32>, y: i32) {
    const BYLINE: &str = " by Felipe Coury   ";
    const X_URL: &str = "https://x.com/fcoury";
    let width = (BYLINE.len() + X_URL.len() + 1) as i32;
    let start = x.unwrap_or((s.w - width) / 2);
    s.label(start, y, BYLINE, GOLD, Some(PANEL));
    s.link(start + BYLINE.len() as i32, y, X_URL, MINT, PANEL);
    s.label(start + width - 1, y, " ", MINT, Some(PANEL));
}

fn title(s: &mut Screen, a: &App) {
    let t = a.time;
    jelly(s, V(78., 27.), 4., t + 2., LILAC);
    jelly(s, V(67., 13.), 11., t, MINT);
    jelly(s, V(53., 30.), 3., t + 1., BLUE);
    logo(s, V(3., 7.));
    let x = s.map(V(3., 0.)).0.round() as i32;
    let y = s.map(V(0., 7.)).1.round() as i32 / 2;
    credit(s, Some(x), y - 2);
    let mid = s.h / 2;
    s.label(x, mid - 1, "Weave a loop. Catch the swarm.", ICE, None);
    s.label(
        x,
        mid,
        "Hunt the Mother of Pearls in the deep.",
        MUTED,
        None,
    );
    s.label(
        x,
        mid + 3,
        "  ENTER   DIVE  »  ",
        INK,
        Some(MINT.mix(ICE, 0.22 + 0.2 * t.sin())),
    );
    s.label(x + 22, mid + 3, "T  Learn to weave", ICE, None);
    s.label(
        x,
        mid + 5,
        &format!(
            "D  Daily dive    TODAY’S BEST  {:06}",
            a.records.daily_best(crate::today())
        ),
        GOLD,
        None,
    );
    s.label(
        x,
        mid + 7,
        &format!("M  Sound {}     Q  Quit", a.sound.label()),
        MUTED,
        None,
    );
    s.label(
        x,
        s.h - 2,
        &format!(
            "BEST  {:06}     BIGGEST CATCH  {}     WINS  {}",
            a.records.best, a.records.haul, a.records.wins
        ),
        GOLD,
        None,
    );
}

fn dotted(s: &mut Screen, a: V, b: V, c: C, t: f32) {
    let len = (b - a).len();
    let dir = (b - a).unit();
    let mut l = t.fract() * 2.2;
    while l < len {
        let p = a + dir * l;
        s.line(p, p, 0.46, c, 0.9);
        l += 2.2;
    }
}

fn arena(s: &mut Screen, a: &App, tint: C) {
    let g = &a.game;
    let t = a.time;
    let corners = [V(0., 0.), V(WIDTH, 0.), V(WIDTH, HEIGHT), V(0., HEIGHT)];
    for i in 0..4 {
        let start = corners[i];
        let end = corners[(i + 1) % 4];
        s.line(start, end, 0.38, tint, 0.49);
        let dir = (end - start).unit();
        for j in 0..((end - start).len() / 4.) as i32 {
            let p = start + dir * (j as f32 * 4.);
            s.line(p, p - dir.perp() * 0.68, 0.26, tint, 0.62);
        }
        s.dot(start, 0.72, ICE);
    }
    for e in &g.foes {
        if !e.warning() || g.phase == Phase::Won {
            continue;
        }
        let c = RED.mix(GOLD, (1. - e.timer / WINDUP) * 0.8);
        if e.kind == Kind::Mother {
            let n = 7 + g.count;
            for j in 0..n {
                let dir = V::polar(j as f32 * TAU / n as f32 + e.phase);
                dotted(s, e.pos + dir * 3., e.pos + dir * 8., c, t * 2.);
            }
        } else {
            let b = e.pos + e.aim * 20.;
            dotted(s, e.pos, b, c, t * 3.);
        }
    }
    let lit = g.foes.iter().any(|e| g.caught(e));
    let thread = if lit { GOLD } else { MINT };
    s.fill(&g.path, thread, if lit { 0.16 } else { 0.11 });
    let tail = g.path[0];
    if g.path.len() > 2 {
        dotted(s, tail, g.pos, thread, t * 1.5);
    }
    for line in g.path.windows(2) {
        s.line(line[0], line[1], 1.55, MINT, 0.17);
        s.line(line[0], line[1], 0.49, MINT, 1.);
    }
    s.ring(tail, 1.26, MINT, 1.);
    if g.phase == Phase::Lesson {
        dotted(s, g.pos, V(56., 31.), MINT, t * 3.);
        s.line(V(54., 29.), V(56., 31.), 0.6, MINT, 1.);
        s.line(V(58., 29.), V(56., 31.), 0.6, MINT, 1.);
    }
    for (ev, age, at) in &a.effects {
        let u = *age;
        match ev {
            Event::Seal { poly, hits, .. } => {
                let c = if hits.is_empty() { BLUE } else { GOLD };
                let fade = (1. - u * 2.3).max(0.);
                if fade > 0. {
                    s.fill(poly, c.mix(ICE, fade), fade * 0.82);
                    for (i, p) in poly.iter().enumerate() {
                        s.line(*p, poly[(i + 1) % poly.len()], 0.55, c, fade);
                    }
                }
                let mut rng = Rng(9);
                for &p in hits {
                    s.ring(p, u * 14., c, fade);
                    for _ in 0..16 {
                        let ray = V::polar(rng.roll() * TAU) * (4. + rng.roll() * 8.);
                        let tip = p + ray * (1. - (1. - u).powi(3));
                        s.line(
                            tip - ray * (0.16 * (1. - u)),
                            tip,
                            0.41,
                            c.mix(ICE, rng.roll()),
                            1. - u,
                        );
                    }
                }
            }
            Event::Hurt => {
                s.glow(*at, 20., RED, 1. - u);
                s.ring(*at, 3. + u * 17., RED, 1. - u);
            }
            Event::Dash => s.ring(*at, u * 7., MINT, (1. - u * 2.).max(0.)),
            Event::Finish => (),
        }
    }
    for e in &g.foes {
        if g.phase != Phase::Won {
            foe(s, e, g, t);
        }
    }
    if g.phase == Phase::Won {
        let eye = g.foes[0].pos;
        let age = a
            .effects
            .iter()
            .find(|(e, _, _)| matches!(e, Event::Finish))
            .map_or(1., |(_, u, _)| *u);
        s.glow(eye, 20., GOLD, 0.9);
        for i in 0..32 {
            let dir = V::polar(t * 0.4 + i as f32 * TAU / 32.);
            let len = if i % 2 == 0 { 16. } else { 8. };
            s.line(
                eye + dir * 3.,
                eye + dir * (3. + len * age),
                0.48,
                GOLD,
                0.62,
            );
        }
        s.ring(eye, age * 46., ICE, 1. - age);
        s.dot(eye, 3., GOLD);
        s.dot(eye, 2.25, ICE);
        return;
    }
    for shot in &g.shots {
        let c = if contains(&g.path, shot.pos) {
            GOLD
        } else {
            RED
        };
        s.glow(shot.pos, 3., c, 0.86);
        s.line(shot.pos - shot.vel.unit() * 1.15, shot.pos, 0.78, c, 1.);
        s.dot(shot.pos, 0.42, ICE);
    }
    let p = g.pos;
    let d = g.dir;
    s.glow(p, 5., MINT, 0.74);
    if g.shield > 0. {
        s.ring(p, 2.54, ICE, 0.72 + 0.21 * (t * 18.).sin());
    }
    if g.dash > 0. {
        s.line(p - d * 6., p, 1., ICE, 0.64);
    }
    for side in [-1., 1.] {
        let fin = p - d * 1.3 + d.perp() * (1.33 * side);
        s.line(fin, p + d * 1.37, 0.67, MINT, 1.);
    }
    s.line(p - d * 0.33, p + d * 1.12, 0.89, ICE, 1.);
    if matches!(g.phase, Phase::Ready | Phase::Lesson) {
        let v = s.map(p);
        s.label(
            v.0 as i32 - 2,
            v.1 as i32 / 2 - (2. * s.scale).ceil() as i32,
            " YOU ",
            INK,
            Some(MINT),
        );
    }
}

fn foe(s: &mut Screen, e: &Foe, g: &Game, t: f32) {
    let p = e.pos;
    let caught = g.caught(e);
    let c = if caught {
        GOLD
    } else {
        match e.kind {
            Kind::Drift => PINK,
            Kind::Needle => RED,
            Kind::Bell => LILAC,
            Kind::Mother => PINK,
        }
    };
    if e.spawn > 0. {
        s.ring(p, e.kind.radius() + e.spawn * 2., c, 0.6);
        s.line(p - V(0.8, 0.), p + V(0.8, 0.), 0.32, c, 0.9);
        s.line(p - V(0., 0.8), p + V(0., 0.8), 0.32, c, 0.9);
        return;
    }
    let bright = c.mix(ICE, if caught || e.warning() { 0.85 } else { 0.46 });
    s.glow(p, e.kind.radius() * 2.8, c, 0.65);
    match e.kind {
        Kind::Drift => {
            let v = (t * 5. + e.phase).sin() * 0.38;
            for k in [-1., 0., 1.] {
                s.line(p + V(k, 0.), p + V(k + v, 1.72 - k * v), 0.34, c, 0.7);
            }
            s.dot(p - V(0., 0.35), 1.32, c);
            s.line(p - V(1.13, 0.), p + V(1.13, 0.), 0.54, bright, 1.);
        }
        Kind::Needle => {
            s.line(p - e.aim * 1.65, p + e.aim * 1.65, 0.69, bright, 1.);
            for side in [-1., 1.] {
                s.line(
                    p - e.aim * 1.38 + e.aim.perp() * side,
                    p + e.aim,
                    0.59,
                    c,
                    1.,
                );
            }
        }
        Kind::Bell => {
            for d in [V(1.45, 0.), V(0., 1.45)] {
                s.line(p - d, p + d, 0.65, c, 1.);
            }
            s.dot(p, 1.43, c);
            s.dot(p, 0.85, bright);
        }
        Kind::Mother => {
            for j in 0..10 {
                let d = V::polar(t * 0.66 + j as f32 * PI / 5.);
                let bend = (t * 2.6 + j as f32).sin();
                let root = p + d * 3.4;
                s.line(
                    root,
                    root + d * (2. + bend) + d.perp() * bend,
                    0.38,
                    c,
                    0.56,
                );
                s.line(p, root, 0.85, c, 1.);
            }
            s.dot(p, 3.2, c.mix(INK, 0.55));
            s.ring(p, 2.84, bright, 0.92);
            s.line(p - V(1., 0.), p + V(1., 0.), 1.27, ICE, 1.);
            s.dot(p + (g.pos - p).unit() * 0.64, 1., INK);
        }
    }
    if caught {
        s.ring(p, e.kind.radius() + 0.72, GOLD, 0.7);
    }
    if e.kind != Kind::Mother {
        s.dot(p, 0.52, if caught || e.warning() { ICE } else { INK });
    }
}

const INTRO: [&str; 5] = [
    "Trap 7 drifters. They hunt your head. Your silk can touch anything.",
    "Trap 10. Red needles lock on, then lunge. Dash through them.",
    "Trap 13. Violet bells shoot. Seal a loop to erase shots inside.",
    "Trap 16. Turn wide. Let the swarm bunch up. Keep an escape route.",
    "Trap the big eye 5 times. Only loops with the eye score here.",
];

fn hud(s: &mut Screen, a: &App) {
    let g = &a.game;
    let left = (s.origin.0 as i32).min((s.w - 74) / 2).max(1);
    let right = s.w - left;
    let lesson = matches!(g.phase, Phase::Lesson | Phase::Turning | Phase::Practice);
    let n = g.foes.iter().filter(|e| g.caught(e)).count();
    for row in [0, 1, s.h - 2, s.h - 1] {
        s.label(0, row, &" ".repeat(s.w as usize), ICE, Some(INK));
    }
    if lesson {
        s.label(left, 0, " SILKWAKE ", INK, Some(MINT));
        s.label(left + 11, 0, "SHALLOWS  /  Practice loop", ICE, Some(INK));
        s.label(right - 12, 0, "ENTER  Skip", MUTED, Some(INK));
        s.center(
            s.h - 1,
            "Solid silk follows you. The dotted line joins your head to your tail.",
            MUTED,
            INK,
        );
        let (prompt, c) = match g.phase {
            Phase::Lesson => (
                "  ↓  /  S    Tap down once to bend your silk around the pair.  ",
                MINT,
            ),
            Phase::Turning => (
                "  Watch the two drifters. They turn gold inside your loop.  ",
                ICE,
            ),
            _ => (
                "  SPACE    Seal the loop and catch both gold drifters.  ",
                GOLD,
            ),
        };
        s.center(s.h - 2, prompt, INK, c);
        return;
    }
    let unit = if g.depth == 4 { "EYE" } else { "NET" };
    s.label(
        left,
        0,
        &format!(" {:02}/05 ", g.depth + 1),
        INK,
        Some(BLUE),
    );
    s.label(left + 8, 0, NAMES[g.depth], ICE, Some(INK));
    s.label(
        left + 8,
        1,
        &format!("{unit}  {:02} / {:02}", g.count, QUOTAS[g.depth]),
        MUTED,
        Some(INK),
    );
    if a.day.is_some() {
        s.label(left, 1, " DAILY ", INK, Some(GOLD));
    }
    let life = "◆ ".repeat(g.life as usize);
    s.center(
        0,
        &format!("LIFE  {life}"),
        if g.life <= 1 { RED } else { PINK },
        INK,
    );
    let (dash, c) = if g.cooldown > 0. {
        (format!("X DASH   {:.1}s", g.cooldown), MUTED)
    } else {
        ("X DASH  READY".into(), MINT)
    };
    s.center(1, &dash, c, INK);
    s.label(
        right - 15,
        0,
        &format!("SCORE  {:08}", g.score),
        ICE,
        Some(INK),
    );
    let bars = (g.clock.max(0.) * 1.6).ceil() as usize;
    s.label(
        right - 15,
        1,
        &format!(
            "×{}     {}{}",
            g.chain.max(1),
            "━".repeat(bars),
            "·".repeat(8 - bars)
        ),
        GOLD,
        Some(INK),
    );

    if g.phase == Phase::Ready {
        s.center(s.h - 2, INTRO[g.depth], ICE, INK);
        s.center(
            s.h - 1,
            "  TAP WASD / ARROWS TO SWIM   •   SPACE seal   X dash   P help  ",
            INK,
            MINT,
        );
        return;
    }
    s.label(left, s.h - 2, "WASD / ↑↓←→  Turn", ICE, Some(INK));
    s.label(right - 15, s.h - 2, "P  Pause / Help", ICE, Some(INK));
    let label = if n > 0 {
        format!("  SPACE   CATCH {n}  ")
    } else {
        "  SPACE   SEAL  ".to_string()
    };
    s.center(
        s.h - 2,
        &label,
        if n > 0 { INK } else { MINT },
        if n > 0 { GOLD } else { PANEL },
    );
    let mut hint = if g.depth == 4 {
        "Catch the big eye. Avoid the burst."
    } else if g.chain == 0 {
        "Turn wide. Catch groups for more points."
    } else {
        "Catch again before the gold bar runs out."
    };
    if g.shield > 0.4 {
        hint = "Shield active. Swim through danger.";
    }
    for (event, _, _) in a.effects.iter().rev() {
        match event {
            Event::Seal {
                hits, points, heal, ..
            } if !hits.is_empty() => {
                let msg = format!(
                    "{} CAUGHT   +{points}{}",
                    hits.len(),
                    if *heal { "   ◆ +1" } else { "" }
                );
                s.center(s.h - 1, &msg, GOLD, INK);
                return;
            }
            Event::Seal { .. } => {
                hint = "Empty loop. Wait for gold.";
                break;
            }
            Event::Hurt => {
                s.center(
                    s.h - 1,
                    &format!("{} hit   ◆ −1    /    Dash restored", g.cause),
                    RED,
                    INK,
                );
                return;
            }
            _ => (),
        }
    }
    s.center(s.h - 1, hint, MUTED, INK);
}

fn modal(s: &mut Screen, h: i32, heading: &str, c: C) -> (i32, i32) {
    s.dim();
    let x = (s.w - 62) / 2;
    let y = (s.h - h) / 2;
    for i in 0..h {
        s.label(x, y + i, &" ".repeat(62), ICE, Some(PANEL));
    }
    s.label(x, y, &"━".repeat(62), c, Some(PANEL));
    s.label(x, y + h - 1, &"━".repeat(62), c, Some(PANEL));
    s.center(y + 2, heading, c, PANEL);
    (x, y)
}

fn pause(s: &mut Screen, a: &App) {
    let (x, y) = modal(s, 21, "Ⅱ    S T I L L   W A T E R    /    PAUSED", MINT);
    for (i, (name, desc)) in [
        ("↑↓←→ / WASD", "Tap to turn. Only your head takes damage."),
        ("SPACE", "Seal the shaded area. Gold foes count."),
        ("X", "Dash through danger. Watch the recharge."),
        ("SCORING", "Catch N for 100 × N². Chain within 5s."),
        ("CHAIN", "Up to ×5. Hits and empty loops reset it."),
        ("SILK", "Limited length. The tail follows you."),
    ]
    .iter()
    .enumerate()
    {
        s.label(x + 3, y + 4 + i as i32, name, MINT, Some(PANEL));
        s.label(x + 17, y + 4 + i as i32, desc, ICE, Some(PANEL));
    }
    s.label(x + 3, y + 11, "ADAPTATIONS", GOLD, Some(PANEL));
    if a.game.gifts.is_empty() {
        s.label(
            x + 3,
            y + 12,
            "Choose one each time you clear a sea.",
            MUTED,
            Some(PANEL),
        );
    }
    for (i, gift) in a.game.gifts.iter().enumerate() {
        let (name, desc) = gift.label();
        s.label(x + 3, y + 12 + i as i32, name, ICE, Some(PANEL));
        s.label(x + 17, y + 12 + i as i32, desc, MUTED, Some(PANEL));
    }
    s.center(
        y + 17,
        &format!(
            "M Sound {}    R Restart seed    Q Abandon dive",
            a.sound.label()
        ),
        MUTED,
        PANEL,
    );
    s.center(y + 18, "  ENTER   RESUME  ", INK, MINT);
}
fn draft(s: &mut Screen, a: &App) {
    let g = &a.game;
    let (x, y) = modal(
        s,
        19,
        &format!(
            "SEA {:02} CLEAR     /     CHOOSE AN ADAPTATION",
            g.depth + 1
        ),
        MINT,
    );
    s.center(
        y + 4,
        &format!(
            "LIFE  {}    SCORE  {:06}    NEXT  {}",
            g.life,
            g.score,
            NAMES[g.depth + 1]
        ),
        ICE,
        PANEL,
    );
    for (i, gift) in g.choices.iter().enumerate() {
        let row = y + 6 + i as i32 * 3;
        let (name, desc) = gift.label();
        let active = i == a.selection;
        let bg = if active { C(17, 63, 78) } else { INK };
        for j in 0..2 {
            s.label(x + 4, row + j, &" ".repeat(54), ICE, Some(bg));
        }
        s.label(
            x + 6,
            row,
            &format!(" {} ", i + 1),
            INK,
            Some(if active { MINT } else { MUTED }),
        );
        s.label(
            x + 11,
            row,
            &name.to_uppercase(),
            if active { MINT } else { ICE },
            Some(bg),
        );
        s.label(x + 11, row + 1, desc, ICE, Some(bg));
    }
    s.center(
        y + 16,
        "↑↓  Browse     ENTER  Take     1–3  Quick pick",
        MUTED,
        PANEL,
    );
}
fn end(s: &mut Screen, a: &App) {
    let g = &a.game;
    let won = g.phase == Phase::Won;
    let (_, y) = if won {
        modal(s, 21, "◈    THE PEARL IS YOURS    ◈", GOLD)
    } else {
        modal(s, 21, "S I L K   S E V E R E D", PINK)
    };
    if won {
        s.center(
            y + 4,
            &format!("Five seas cleared.  +{} for surviving life.", 5000 * g.life),
            ICE,
            PANEL,
        );
    } else {
        s.center(
            y + 4,
            &format!(
                "SEA {:02}   /   {}   /   Hit by {}",
                g.depth + 1,
                NAMES[g.depth],
                g.cause
            ),
            ICE,
            PANEL,
        );
    }
    s.center(
        y + 6,
        if a.new_best {
            "★  PERSONAL BEST  ★"
        } else {
            "DIVE SCORE"
        },
        GOLD,
        PANEL,
    );
    s.center(y + 7, &format!("  {:08}  ", g.score), INK, GOLD);
    s.center(
        y + 9,
        &format!(
            "BEST  {:06}    BIGGEST LOOP  {}    WINS  {}",
            a.records.best, g.haul, a.records.wins
        ),
        MUTED,
        PANEL,
    );
    let tip = match g.cause {
        _ if won => "Next dive, chase a ×5 chain and a bigger catch.",
        "Shot" | "Bell" => "Shots vanish when you seal around them.",
        "Needle" => "Cross the red line early. Needles lock their aim.",
        "Mother" => "Dash past the eye. Catch it to delay a burst.",
        _ => "Turn wide. Bait a swarm into your wake. Dash out.",
    };
    s.center(y + 11, tip, ICE, PANEL);
    if let Some(day) = a.day {
        s.center(
            y + 8,
            &format!("DAILY BEST   {:08}", a.records.daily_best(day)),
            GOLD,
            PANEL,
        );
    }
    if !a.saved {
        s.center(y + 12, "Could not save records to disk.", RED, PANEL);
    }
    s.center(y + 14, "  ENTER   NEW DIVE  ", INK, MINT);
    s.center(
        y + 16,
        if a.day.is_some() {
            "R  Retry daily     ESC  Title      Q  Quit"
        } else {
            "R  Retry seed      ESC  Title      Q  Quit"
        },
        MUTED,
        PANEL,
    );
    credit(s, None, y + 18);
}
