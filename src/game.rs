use std::f32::consts::TAU;
use std::ops::{Add, Mul, Sub};

pub const WIDTH: f32 = 84.;
pub const HEIGHT: f32 = 40.;
pub const WINDUP: f32 = 0.84;
pub const DT: f32 = 1. / 60.;
pub const NAMES: [&str; 5] = [
    "SUNLIT SHELF",
    "NEEDLE REEF",
    "BELL GARDEN",
    "THE TRENCH",
    "MOTHER OF PEARLS",
];
pub const QUOTAS: [u32; 5] = [7, 10, 13, 16, 5];

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V(pub f32, pub f32);
impl V {
    pub fn len(self) -> f32 {
        (self.0 * self.0 + self.1 * self.1).sqrt()
    }
    pub fn unit(self) -> Self {
        self * (1. / self.len().max(0.001))
    }
    pub fn polar(a: f32) -> Self {
        Self(a.cos(), a.sin())
    }
    pub fn perp(self) -> Self {
        Self(-self.1, self.0)
    }
    fn clamp(self, pad: f32) -> Self {
        Self(
            self.0.clamp(pad, WIDTH - pad),
            self.1.clamp(pad, HEIGHT - pad),
        )
    }
}
impl Add for V {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self(self.0 + r.0, self.1 + r.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self(self.0 - r.0, self.1 - r.1)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, r: f32) -> Self {
        Self(self.0 * r, self.1 * r)
    }
}

pub struct Rng(pub u64);
impl Rng {
    pub fn roll(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / 16777216.
    }
}

// Even-odd fill supports figure eights as well as simple loops.
pub fn contains(poly: &[V], p: V) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut a = *poly.last().unwrap();
    let mut inside = false;
    for &b in poly {
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) {
            inside = !inside;
        }
        a = b;
    }
    inside
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Drift,
    Needle,
    Bell,
    Mother,
}
impl Kind {
    pub fn radius(self) -> f32 {
        match self {
            Self::Drift => 1.65,
            Self::Needle => 1.55,
            Self::Bell => 1.85,
            Self::Mother => 3.5,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Drift => "Drifter",
            Self::Needle => "Needle",
            Self::Bell => "Bell",
            Self::Mother => "Mother",
        }
    }
}
pub struct Foe {
    pub kind: Kind,
    pub pos: V,
    pub aim: V,
    pub timer: f32,
    pub phase: f32,
    pub spawn: f32,
}
impl Foe {
    fn new(kind: Kind, pos: V, phase: f32) -> Self {
        Self {
            kind,
            pos,
            aim: V(-1., 0.),
            timer: 1.6 + phase * 0.35,
            phase,
            spawn: 0.,
        }
    }
    pub fn warning(&self) -> bool {
        self.kind != Kind::Drift && self.timer > 0. && self.timer <= WINDUP
    }
}
pub struct Shot {
    pub pos: V,
    pub vel: V,
}
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Gift {
    Spool,
    Heart,
    Slip,
    Shell,
    Leech,
    Tide,
    Luck,
    Frost,
}
impl Gift {
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Spool => ("Longfin", "Your trail grows 40% longer."),
            Self::Heart => ("Twin hearts", "Gain two life, even above full."),
            Self::Slip => ("Flying fish", "Dash recharges in half the time."),
            Self::Shell => ("Glass scale", "Each catch shields you for 0.65s."),
            Self::Leech => ("Blood coral", "Catch 4+ together to heal 1, up to 3."),
            Self::Tide => ("Undertow", "Each catch clears every shot."),
            Self::Luck => ("Gilt gills", "Double points for catches of 3+."),
            Self::Frost => ("Cold front", "Enemy shots travel 35% slower."),
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Phase {
    Lesson,
    Turning,
    Practice,
    Ready,
    Swim,
    Draft,
    Dead,
    Won,
}
pub enum Event {
    Seal {
        poly: Vec<V>,
        hits: Vec<V>,
        points: u32,
        heal: bool,
    },
    Hurt,
    Dash,
    Finish,
}
pub struct Game {
    pub seed: u64,
    rng: Rng,
    pub phase: Phase,
    pub depth: usize,
    pub life: u32,
    pub score: u32,
    pub haul: u32,
    pub count: u32,
    pub chain: u32,
    pub clock: f32,
    pub elapsed: f32,
    pub cause: &'static str,
    pub pos: V,
    pub dir: V,
    pub path: Vec<V>,
    length: f32,
    pub dash: f32,
    pub cooldown: f32,
    pub shield: f32,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    spawn_in: f32,
    pub gifts: Vec<Gift>,
    pub choices: Vec<Gift>,
    pub events: Vec<Event>,
}
impl Game {
    pub fn new(seed: u64, lesson: bool) -> Self {
        let mut g = Self {
            seed,
            rng: Rng(seed),
            phase: Phase::Ready,
            depth: 0,
            life: 3,
            score: 0,
            haul: 0,
            count: 0,
            chain: 0,
            clock: 0.,
            elapsed: 0.,
            cause: "",
            pos: V::default(),
            dir: V(1., 0.),
            path: vec![],
            length: 0.,
            dash: 0.,
            cooldown: 0.,
            shield: 0.,
            foes: vec![],
            shots: vec![],
            spawn_in: 0.,
            gifts: vec![],
            choices: vec![],
            events: vec![],
        };
        if lesson {
            g.phase = Phase::Lesson;
            g.pos = V(56., 9.);
            g.path = vec![V(28., 9.), g.pos];
            g.length = 28.;
            for pos in [V(42., 15.), V(50., 20.)] {
                g.foes.push(Foe::new(Kind::Drift, pos, pos.0));
            }
        } else {
            g.begin();
        }
        g
    }
    // Replaying a seed preserves each opening and draft, even if
    // more reinforcements arrived on a previous attempt.
    fn stream(&self, salt: u64) -> Rng {
        Rng(self.seed ^ (2 * self.depth as u64 + salt).wrapping_mul(0x9e3779b97f4a7c15))
    }
    pub fn begin(&mut self) {
        self.rng = self.stream(0);
        self.phase = Phase::Ready;
        self.elapsed = 0.;
        self.count = 0;
        self.pos = V(18., 20.);
        self.dir = V(1., 0.);
        self.reset_path();
        self.shots.clear();
        self.foes.clear();
        self.shield = 1.;
        self.dash = 0.;
        self.cooldown = 0.;
        self.spawn_in = 2.;
        if self.depth == 4 {
            self.foes.push(Foe::new(Kind::Mother, V(42., 20.), 0.));
        }
        for _ in 0..[6, 7, 8, 9, 5][self.depth] {
            self.spawn(true);
        }
    }
    fn spawn(&mut self, initial: bool) {
        let k = self.rng.roll();
        let kind = if self.depth >= 2
            && k < 0.23
            && self.foes.iter().filter(|e| e.kind == Kind::Bell).count() < 3
        {
            Kind::Bell
        } else if self.depth > 0 && (0.23..0.53).contains(&k) {
            Kind::Needle
        } else {
            Kind::Drift
        };
        for _ in 0..50 {
            let pos = V(6. + self.rng.roll() * 72., 6. + self.rng.roll() * 28.);
            if (self.pos - pos).len() < 11. || self.foes.iter().any(|e| (e.pos - pos).len() < 5.) {
                continue;
            }
            let mut foe = Foe::new(kind, pos, self.rng.roll() * TAU);
            if !initial {
                foe.spawn = 1.;
            }
            self.foes.push(foe);
            break;
        }
    }
    fn has(&self, gift: Gift) -> bool {
        self.gifts.contains(&gift)
    }
    pub fn choose(&mut self, i: usize) {
        if self.phase != Phase::Draft {
            return;
        }
        let gift = self.choices[i];
        if gift == Gift::Heart {
            self.life += 2;
        }
        self.gifts.push(gift);
        self.depth += 1;
        self.begin();
    }
    pub fn steer(&mut self, dir: V) {
        match self.phase {
            Phase::Lesson if dir == V(0., 1.) => self.phase = Phase::Turning,
            Phase::Ready => self.phase = Phase::Swim,
            Phase::Swim => (),
            _ => return,
        }
        self.dir = dir;
    }
    pub fn boost(&mut self) {
        if self.phase != Phase::Swim || self.cooldown > 0. {
            return;
        }
        self.dash = 0.22;
        self.cooldown = if self.has(Gift::Slip) { 1.6 } else { 3.2 };
        self.shield = self.shield.max(0.38);
        self.events.push(Event::Dash);
    }
    fn reset_path(&mut self) {
        self.path = vec![self.pos];
        self.length = 0.;
    }
    fn advance(&mut self) {
        let speed = if self.dash > 0. { 58. } else { 21. };
        let next = (self.pos + self.dir * (speed * DT)).clamp(1.);
        if self.pos == next {
            return;
        }
        self.length += (next - self.pos).len();
        // Keep only turns so point tests and drawing cost depend on input, not ticks.
        let n = self.path.len();
        if n >= 2 && ((self.pos - self.path[n - 2]).unit() - self.dir).len() < 0.001 {
            self.path[n - 1] = next;
        } else {
            self.path.push(next);
        }
        self.pos = next;
        let max = if self.has(Gift::Spool) { 77. } else { 55. };
        while self.length > max && self.path.len() > 1 {
            let segment = self.path[1] - self.path[0];
            let excess = self.length - max;
            if segment.len() <= excess {
                self.path.remove(0);
                self.length -= segment.len();
            } else {
                self.path[0] = self.path[0] + segment.unit() * excess;
                self.length = max;
            }
        }
    }
    pub fn caught(&self, e: &Foe) -> bool {
        e.spawn <= 0. && contains(&self.path, e.pos)
    }
    pub fn seal(&mut self) {
        let practice = self.phase == Phase::Practice;
        if !(practice || self.phase == Phase::Swim) || self.length < 1. {
            return;
        }
        let mut hits = vec![];
        let mut pearl = false;
        self.foes.retain_mut(|e| {
            if e.spawn > 0. || !contains(&self.path, e.pos) {
                return true;
            }
            hits.push(e.pos);
            if e.kind == Kind::Mother {
                pearl = true;
                // A catch changes the next volley angles. Give the new pattern a full warning.
                if e.warning() {
                    e.timer = WINDUP;
                }
                return true;
            }
            false
        });
        let n = hits.len() as u32;
        let mut points = 0;
        let heal = n >= 4 && self.has(Gift::Leech) && self.life < 3;
        if heal {
            self.life += 1;
        }
        if n > 0 && !practice {
            self.chain = (self.chain + 1).min(5);
            self.clock = 5.;
            self.haul = self.haul.max(n);
            self.count += if self.depth < 4 { n } else { u32::from(pearl) };
            let mult = if self.has(Gift::Luck) && n >= 3 { 2 } else { 1 };
            // Only boss catches score in the last sea, so endless reinforcements
            // cannot be farmed for the high score.
            if self.depth < 4 || pearl {
                points = (100 * n * n + if pearl { 800 } else { 0 }) * self.chain * mult;
            }
            self.shield = self
                .shield
                .max(if self.has(Gift::Shell) { 0.65 } else { 0.15 });
        } else {
            self.chain = 0;
            self.clock = 0.;
        }
        let sweep = n > 0 && self.has(Gift::Tide);
        self.shots
            .retain(|s| !sweep && !contains(&self.path, s.pos));
        self.score += points;
        self.events.push(Event::Seal {
            poly: std::mem::take(&mut self.path),
            hits,
            points,
            heal,
        });
        self.reset_path();
        if practice {
            self.begin();
            return;
        }
        if self.count >= QUOTAS[self.depth] {
            self.events.push(Event::Finish);
            if self.depth == 4 {
                self.phase = Phase::Won;
                self.score += 5000 * self.life;
            } else {
                self.phase = Phase::Draft;
                use Gift::*;
                self.choices = [Spool, Heart, Slip, Shell, Leech, Tide, Luck, Frost]
                    .into_iter()
                    .filter(|g| !self.has(*g) && (self.depth > 0 || !matches!(g, Tide | Frost)))
                    .collect();
                let mut draft = self.stream(1);
                for i in 0..3 {
                    let j = i + (draft.roll() * (self.choices.len() - i) as f32) as usize;
                    self.choices.swap(i, j);
                }
                self.choices.truncate(3);
            }
        }
    }
    pub fn tick(&mut self) {
        if self.phase == Phase::Turning {
            self.advance();
            if self.pos.1 >= 31. {
                self.phase = Phase::Practice;
            }
            return;
        }
        if self.phase != Phase::Swim {
            return;
        }
        self.elapsed += DT;
        self.advance();
        self.clock -= DT;
        if self.clock <= 0. {
            self.chain = 0;
        }
        self.dash -= DT;
        self.cooldown -= DT;
        self.shield -= DT;
        self.spawn_in -= DT;
        if self.spawn_in <= 0. && self.foes.len() < [9, 11, 13, 15, 10][self.depth] {
            self.spawn(false);
            self.spawn_in = if self.foes.len() < 5 {
                0.45
            } else {
                [2., 1.6, 1.25, 1., 1.65][self.depth]
            };
        }
        self.swarm();
        let step = if self.has(Gift::Frost) { DT * 0.65 } else { DT };
        for s in &mut self.shots {
            s.pos = s.pos + s.vel * step;
        }
        self.shots.retain(|s| s.pos.clamp(0.) == s.pos);
        if self.shield > 0. {
            return;
        }
        let mut cause = self
            .foes
            .iter()
            .find(|e| e.spawn <= 0. && (e.pos - self.pos).len() < e.kind.radius() + 0.55)
            .map(|e| e.kind.name());
        if cause.is_none() && self.shots.iter().any(|s| (s.pos - self.pos).len() < 1.3) {
            cause = Some("Shot");
        }
        if let Some(name) = cause {
            self.cause = name;
            self.life -= 1;
            self.events.push(Event::Hurt);
            self.shield = 2.;
            self.cooldown = 0.;
            self.clock = 0.;
            self.chain = 0;
            self.shots.retain(|s| (s.pos - self.pos).len() > 10.);
            if self.life == 0 {
                self.phase = Phase::Dead;
                self.events.push(Event::Finish);
            }
        }
    }
    fn swarm(&mut self) {
        let speed = 4. + self.depth as f32 * 0.78 + (self.elapsed / 18.).min(3.);
        for i in 0..self.foes.len() {
            let mut repel = V::default();
            for other in &self.foes {
                let delta = self.foes[i].pos - other.pos;
                repel =
                    repel + delta.unit() * (3. * (other.kind.radius() + 3. - delta.len()).max(0.));
            }
            let e = &mut self.foes[i];
            if e.spawn > 0. {
                e.spawn -= DT;
                continue;
            }
            let chase = (self.pos - e.pos).unit();
            let wave = (self.elapsed * 2. + e.phase).sin();
            if e.timer > WINDUP {
                e.aim = chase;
            }
            e.timer -= DT;
            let mut vel = chase * speed + chase.perp() * (wave * 3.) + repel;
            match e.kind {
                Kind::Drift => (),
                Kind::Needle => {
                    if e.warning() {
                        continue;
                    }
                    if e.timer <= 0. {
                        vel = e.aim * 34.;
                        if e.timer < -0.58 {
                            e.timer = 2.6 + 0.3 * wave;
                        }
                    }
                }
                Kind::Bell => {
                    if e.warning() {
                        continue;
                    }
                    if e.timer <= 0. {
                        self.shots.push(Shot {
                            pos: e.pos,
                            vel: e.aim * 16.,
                        });
                        e.timer = 3.3 + wave * 0.5;
                    }
                    vel = vel * 0.4;
                }
                Kind::Mother => {
                    let t = self.elapsed;
                    e.pos = V(42. + 13. * (t * 0.54).sin(), 20. + 6. * (t * 0.85).sin());
                    if e.timer <= 0. {
                        let n = 7 + self.count;
                        for j in 0..n {
                            self.shots.push(Shot {
                                pos: e.pos,
                                vel: V::polar(j as f32 * TAU / n as f32 + e.phase) * 11.,
                            });
                        }
                        e.phase += 0.38;
                        e.timer = 3.4 - self.count as f32 * 0.22;
                    }
                    continue;
                }
            }
            e.pos = (e.pos + vel * DT).clamp(2.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_stops_with_two_targets_and_starts_an_unscored_run() {
        let mut g = Game::new(11, true);
        g.steer(V(0., 1.));
        for _ in 0..120 {
            g.tick();
        }
        assert_eq!(g.phase, Phase::Practice);
        assert_eq!(g.foes.iter().filter(|e| g.caught(e)).count(), 2);
        g.seal();
        assert_eq!((g.phase, g.score, g.count), (Phase::Ready, 0, 0));
    }

    #[test]
    fn crossing_trail_catches_in_both_lobes() {
        let poly = [V(0., 0.), V(8., 8.), V(0., 8.), V(8., 0.)];
        assert!(contains(&poly, V(4., 1.)));
        assert!(contains(&poly, V(4., 7.)));
        assert!(!contains(&poly, V(1., 4.)));
    }

    #[test]
    fn old_turns_fall_off_when_trail_reaches_length_limit() {
        let mut g = Game::new(11, false);
        g.steer(V(0., 1.));
        g.advance();
        g.steer(V(1., 0.));
        for _ in 0..180 {
            g.advance();
        }
        assert_eq!(g.path.len(), 2);
        assert!(((g.path[1] - g.path[0]).len() - 55.).abs() < 0.001);
    }

    #[test]
    fn dash_avoids_damage_and_taking_damage_restores_dash() {
        let mut g = Game::new(11, false);
        g.foes.clear();
        g.steer(V(1., 0.));
        g.shield = 0.;
        g.boost();
        g.shots.push(Shot {
            pos: g.pos,
            vel: V::default(),
        });
        for _ in 0..30 {
            g.tick();
        }
        assert_eq!(g.life, 3);
        assert!(g.cooldown > 0.);
        g.shots.push(Shot {
            pos: g.pos,
            vel: V::default(),
        });
        g.tick();
        assert_eq!((g.life, g.cooldown), (2, 0.));
    }

    fn seal_at(g: &mut Game, p: V) {
        g.pos = p + V(3., 3.);
        g.path = vec![p + V(-3., 3.), p + V(-3., -3.), p + V(3., -3.), g.pos];
        g.length = 18.;
        g.seal();
    }

    #[test]
    fn each_depth_offers_three_distinct_unowned_gifts() {
        let mut g = Game::new(11, false);
        for &quota in &QUOTAS[..4] {
            g.steer(V(1., 0.));
            g.count = quota - 1;
            let p = g.foes[0].pos;
            seal_at(&mut g, p);
            assert_eq!(g.phase, Phase::Draft);
            assert_eq!(g.choices.len(), 3);
            for (i, gift) in g.choices.iter().enumerate() {
                assert!(!g.gifts.contains(gift) && !g.choices[..i].contains(gift));
            }
            g.choose(1);
        }
        assert_eq!((g.phase, g.depth, g.gifts.len()), (Phase::Ready, 4, 4));
    }

    #[test]
    fn reinforcements_do_not_reroll_the_draft_or_next_opening() {
        let mut a = Game::new(18, false);
        let mut b = Game::new(18, false);
        b.spawn(false);
        for g in [&mut a, &mut b] {
            g.steer(V(1., 0.));
            g.count = QUOTAS[0] - 1;
            seal_at(g, g.foes[0].pos);
        }
        assert_eq!(a.choices, b.choices);
        a.choose(0);
        b.choose(0);
        assert_eq!(a.foes.len(), b.foes.len());
        for (x, y) in a.foes.iter().zip(&b.foes) {
            assert_eq!((x.kind, x.pos), (y.kind, y.pos));
        }
    }

    #[test]
    fn only_mother_scores_in_last_sea_and_new_volley_gets_full_warning() {
        let mut g = Game::new(11, false);
        g.depth = 4;
        g.begin();
        g.steer(V(1., 0.));
        let p = g.foes[1].pos;
        seal_at(&mut g, p);
        assert_eq!((g.count, g.score), (0, 0));
        let center = g.foes[0].pos;
        g.foes[0].timer = DT;
        seal_at(&mut g, center);
        assert_eq!(g.foes[0].timer, WINDUP);
        assert_eq!(g.count, 1);
        assert!(g.score > 0);
        for _ in 1..QUOTAS[4] {
            assert_eq!(g.phase, Phase::Swim);
            seal_at(&mut g, center);
        }
        assert_eq!(g.phase, Phase::Won);
    }
}
