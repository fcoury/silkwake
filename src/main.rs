mod game;
mod records;
mod screen;
mod sound;
mod view;

use crossterm::{
    cursor,
    event::{self, Event as Input, KeyCode as Key, KeyEventKind, KeyModifiers},
    execute, terminal,
};
use game::{Event, Game, Phase, DT, V};
use records::Records;
use screen::Screen;
use sound::{Cue, Sound};
use std::{
    io::{self, IsTerminal},
    time::{Duration, Instant, SystemTime},
};

struct App {
    game: Game,
    records: Records,
    sound: Sound,
    title: bool,
    day: Option<u64>,
    paused: bool,
    taught: bool,
    time: f32,
    effects: Vec<(Event, f32, V)>,
    freeze: f32,
    selection: usize,
    new_best: bool,
    saved: bool,
}
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}
fn today() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}

impl App {
    fn start(&mut self, seed: u64, lesson: bool, day: Option<u64>) {
        self.title = false;
        self.day = day;
        self.paused = false;
        self.game = Game::new(seed, lesson);
        self.effects.clear();
        self.freeze = 0.;
        self.sound.play(Cue::Start);
    }
    fn key(&mut self, key: Key) -> bool {
        use Key::*;
        let key = match key {
            Char(c) => Char(c.to_ascii_lowercase()),
            other => other,
        };
        if key == Char('m') {
            self.sound.toggle();
            return true;
        }
        if self.title {
            match key {
                Char('q') | Esc => return false,
                Enter | Char(' ') => self.start(seed(), !self.taught, None),
                Char('d') => {
                    let day = today();
                    self.start(day, !self.taught, Some(day));
                }
                Char('t') => self.start(seed(), true, None),
                _ => (),
            }
            return true;
        }
        if matches!(self.game.phase, Phase::Dead | Phase::Won) {
            match key {
                Enter => self.start(seed(), false, None),
                Char('r') => self.start(self.game.seed, false, self.day),
                Esc => self.title = true,
                Char('q') => return false,
                _ => (),
            }
            return true;
        }
        if self.paused {
            match key {
                Esc | Char('p') | Enter => self.paused = false,
                Char('q') => self.title = true,
                Char('r') => self.start(self.game.seed, false, self.day),
                _ => (),
            }
            return true;
        }
        if matches!(key, Esc | Char('p' | 'q')) {
            self.paused = true;
            return true;
        }
        let dir = match key {
            Up | Char('w' | 'k') => Some(V(0., -1.)),
            Down | Char('s' | 'j') => Some(V(0., 1.)),
            Left | Char('a' | 'h') => Some(V(-1., 0.)),
            Right | Char('d' | 'l') => Some(V(1., 0.)),
            _ => None,
        };
        if self.game.phase == Phase::Draft {
            if let Some(d) = dir {
                self.selection = (self.selection + if d.0 + d.1 > 0. { 1 } else { 2 }) % 3;
            }
            let i = match key {
                Char(c @ '1'..='3') => c as usize - '1' as usize,
                Enter => self.selection,
                _ => return true,
            };
            self.game.choose(i);
            self.sound.play(if self.game.depth == 4 {
                Cue::Boss
            } else {
                Cue::Pick
            });
            self.effects.clear();
            self.freeze = 0.;
        } else if matches!(
            self.game.phase,
            Phase::Lesson | Phase::Turning | Phase::Practice
        ) && key == Enter
        {
            self.game.begin();
            self.taught = true;
        } else if let Some(d) = dir {
            self.game.steer(d);
        } else if key == Char(' ') {
            self.game.seal();
            self.taught |= self.game.phase == Phase::Ready;
        } else if key == Char('x') {
            self.game.boost();
        }
        self.process();
        true
    }
    fn process(&mut self) {
        for event in self.game.events.drain(..) {
            let cue = match &event {
                Event::Dash => Cue::Anchor,
                Event::Hurt => {
                    self.freeze = 0.22;
                    Cue::Hit
                }
                Event::Seal { hits, .. } if hits.is_empty() => Cue::Miss,
                Event::Seal { hits, .. } => {
                    self.freeze = 0.07 + 0.02 * hits.len() as f32;
                    Cue::Catch(hits.len() as u32)
                }
                Event::Finish => {
                    self.selection = 0;
                    if self.game.phase == Phase::Draft {
                        Cue::Clear
                    } else {
                        let win = self.game.phase == Phase::Won;
                        self.new_best = self.game.score > self.records.best;
                        self.saved =
                            self.records
                                .record(self.game.score, self.game.haul, win, self.day);
                        if win {
                            Cue::Win
                        } else {
                            Cue::Lose
                        }
                    }
                }
            };
            self.sound.play(cue);
            self.effects.push((event, 0., self.game.pos));
        }
    }
    fn tick(&mut self) {
        if self.paused && !self.title {
            return;
        }
        self.time = (self.time + DT) % 3600.;
        if self.title {
            return;
        }
        for (_, age, _) in &mut self.effects {
            *age += DT;
        }
        self.effects.retain(|(_, age, _)| *age < 1.);
        if self.freeze > 0. {
            self.freeze -= DT;
        } else {
            self.game.tick();
            self.process();
        }
    }
    fn suspend(&mut self) {
        if !self.title && matches!(self.game.phase, Phase::Swim | Phase::Turning) {
            self.paused = true;
        }
    }
}

struct Terminal;
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            terminal::EndSynchronizedUpdate,
            event::DisableFocusChange,
            cursor::Show,
            terminal::EnableLineWrap,
            terminal::LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}
fn main() -> io::Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err(io::Error::other("Silkwake needs an interactive terminal."));
    }
    terminal::enable_raw_mode()?;
    let _restore = Terminal;
    let mut out = io::stdout();
    execute!(
        out,
        terminal::EnterAlternateScreen,
        terminal::DisableLineWrap,
        cursor::Hide,
        event::EnableFocusChange
    )?;
    let mut screen = Screen::new(terminal::size()?);
    let records = Records::load();
    let mut app = App {
        game: Game::new(0, false),
        taught: records.best > 0,
        records,
        sound: Sound::default(),
        title: true,
        day: None,
        paused: false,
        time: 0.,
        effects: vec![],
        freeze: 0.,
        selection: 0,
        new_best: false,
        saved: true,
    };
    let mut prev = Instant::now();
    let mut lag = 0.;
    let mut last_action = None;
    let mut activity = Instant::now();
    loop {
        let now = Instant::now();
        let elapsed = now.duration_since(prev).as_secs_f32();
        prev = now;
        if elapsed > 0.5 {
            app.suspend();
        }
        lag += elapsed.min(0.067);
        while lag >= DT {
            if !screen.small() {
                app.tick();
            }
            lag -= DT;
        }
        view::draw(&mut screen, &app);
        screen.flush(&mut out)?;
        let fps = if app.title { 24 } else { 40 };
        let resting = app.title || !matches!(app.game.phase, Phase::Swim | Phase::Turning);
        let idle = screen.small()
            || (!app.title && app.paused)
            || (resting && activity.elapsed().as_secs() > 90);
        let mut deadline = now
            + if idle {
                Duration::from_secs(5)
            } else {
                Duration::from_secs_f32(1. / fps as f32)
            };
        while event::poll(deadline.saturating_duration_since(Instant::now()))? {
            activity = Instant::now();
            match event::read()? {
                Input::Resize(w, h) => {
                    screen = Screen::new((w, h));
                    execute!(out, terminal::Clear(terminal::ClearType::All))?;
                    app.suspend();
                }
                Input::FocusLost => app.suspend(),
                Input::Key(k) if k.kind == KeyEventKind::Press => {
                    if k.code == Key::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                        return Ok(());
                    }
                    if screen.small() {
                        if k.code == Key::Char('q') {
                            return Ok(());
                        }
                        continue;
                    }
                    // Legacy terminals report repeat as press. Suppress bursts of
                    // identical action keys without slowing direction changes.
                    let t = Instant::now();
                    let repeat = last_action.is_some_and(|(code, when)| {
                        code == k.code && t.duration_since(when) < Duration::from_millis(95)
                    });
                    last_action = Some((k.code, t));
                    if !repeat {
                        let before = (app.title, app.paused, app.game.phase, app.game.dir);
                        if !app.key(k.code) {
                            return Ok(());
                        }
                        // Bring the next frame forward on input, but don't let
                        // bursts of keys render faster than the simulation.
                        if before != (app.title, app.paused, app.game.phase, app.game.dir) {
                            deadline = now + Duration::from_secs_f32(DT);
                        }
                    }
                }
                _ => (),
            }
            if idle {
                break;
            }
        }
        if idle {
            prev = Instant::now();
        }
    }
}
