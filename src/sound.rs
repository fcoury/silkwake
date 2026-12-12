#[derive(Clone, Copy)]
pub enum Cue {
    Start,
    Anchor,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Catch(u32),
    Miss,
    Hit,
    Clear,
    Boss,
    Win,
    Lose,
    Pick,
}

#[cfg(target_os = "macos")]
pub use audio::Sound;

#[cfg(not(target_os = "macos"))]
#[derive(Default)]
pub struct Sound {}

#[cfg(not(target_os = "macos"))]
impl Sound {
    pub fn label(&self) -> &'static str {
        "N/A"
    }
    pub fn toggle(&mut self) {}
    pub fn play(&self, _cue: Cue) {}
}

#[cfg(target_os = "macos")]
mod audio {
    use super::Cue;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::f64::consts::TAU;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{sync_channel, SyncSender},
        Arc,
    };

    #[derive(Default)]
    pub struct Sound {
        output: Option<(cpal::Stream, SyncSender<Cue>)>,
        failed: Arc<AtomicBool>,
    }

    impl Sound {
        pub fn label(&self) -> &'static str {
            if self.failed.load(Ordering::Relaxed) {
                "N/A"
            } else if self.output.is_some() {
                "ON"
            } else {
                "OFF"
            }
        }

        pub fn toggle(&mut self) {
            let was_on = self.output.take().is_some();
            if self.failed.swap(false, Ordering::Relaxed) || !was_on {
                self.output = self.open();
                if self.output.is_none() {
                    self.failed.store(true, Ordering::Relaxed);
                }
                self.play(Cue::Anchor);
            }
        }

        pub fn play(&self, cue: Cue) {
            if let Some((_, tx)) = &self.output {
                let _ = tx.try_send(cue);
            }
        }

        fn open(&self) -> Option<(cpal::Stream, SyncSender<Cue>)> {
            let device = cpal::default_host().default_output_device()?;
            let config = device.default_output_config().ok()?.config();
            let channels = config.channels as usize;
            let dt = 1.0 / f64::from(config.sample_rate);
            let (tx, rx) = sync_channel(16);
            let failed = Arc::clone(&self.failed);
            let mut synth = Synth::new();
            let stream = device
                .build_output_stream(
                    config,
                    move |data: &mut [f32], _| {
                        for cue in rx.try_iter() {
                            synth.trigger(cue);
                        }
                        for frame in data.chunks_exact_mut(channels) {
                            let [left, right] = synth.frame(dt);
                            if channels == 1 {
                                frame[0] = (left + right) * 0.5;
                            } else {
                                frame[0] = left;
                                frame[1] = right;
                                frame[2..].fill(0.0);
                            }
                        }
                    },
                    move |err| match err.kind() {
                        cpal::ErrorKind::Xrun
                        | cpal::ErrorKind::RealtimeDenied
                        | cpal::ErrorKind::DeviceChanged => (),
                        _ => failed.store(true, Ordering::Relaxed),
                    },
                    None,
                )
                .ok()?;
            stream.play().ok()?;
            Some((stream, tx))
        }
    }

    struct Note {
        start: f64,
        duration: f64,
        hz: f64,
        pan: f64,
    }

    struct Synth {
        time: f64,
        notes: Vec<Note>,
    }

    impl Synth {
        fn new() -> Self {
            Self {
                time: 0.0,
                notes: Vec::with_capacity(32),
            }
        }

        // Semitones above D4. Each catch adds another bell to the same rising figure.
        fn trigger(&mut self, cue: Cue) {
            let (pitches, spacing, duration): (&[i8], f64, f64) = match cue {
                Cue::Start => (&[12, 7, 2, 0, -12], 0.115, 0.95),
                Cue::Anchor => (&[7, 12], 0.055, 0.29),
                Cue::Catch(n) => (
                    &[-12, 7, 12, 15, 17, 19, 22, 24][..2 + n.min(6) as usize],
                    0.058,
                    0.66,
                ),
                Cue::Miss => (&[2, -5], 0.07, 0.26),
                Cue::Hit => (&[-12, -13, -24], 0.083, 0.43),
                Cue::Clear => (&[0, 7, 12, 14, 19], 0.128, 1.1),
                Cue::Boss => (&[-24, -12, -11, -24, -18], 0.29, 1.42),
                Cue::Win => (&[-12, 0, 7, 12, 16, 19, 24], 0.16, 1.64),
                Cue::Lose => (&[10, 7, 3, 0, -12], 0.26, 1.37),
                Cue::Pick => (&[5, 10, 17], 0.081, 0.55),
            };
            for (i, &pitch) in pitches.iter().enumerate() {
                if self.notes.len() == self.notes.capacity() {
                    break;
                }
                self.notes.push(Note {
                    start: self.time + spacing * i as f64,
                    duration,
                    hz: 293.665 * (pitch as f64 / 12.0).exp2(),
                    pan: (2.4 * i as f64).sin() * 0.31,
                });
            }
        }

        fn frame(&mut self, dt: f64) -> [f32; 2] {
            let t = self.time;
            self.time += dt;
            // A low open fifth with a slow stereo swell.
            let swell = (t * 0.47).sin();
            let gain = (0.007 + 0.003 * swell) * t.min(1.0);
            let bass = gain * ((t * TAU * 73.416).sin() + 0.5 * (t * TAU * 146.83).sin());
            let mut mix = [
                bass + gain * 0.4 * (t * TAU * 220.0 + swell).sin(),
                bass + gain * 0.4 * (t * TAU * 220.2 - swell).sin(),
            ];
            self.notes.retain(|note| {
                let age = t - note.start;
                if age < 0.0 {
                    return true;
                }
                if age >= note.duration {
                    return false;
                }
                let fade = 1.0 - age / note.duration;
                let env = (age * 150.0).min(1.0) * fade * fade;
                let phase = TAU * age * note.hz;
                let value = if note.hz < 180.0 {
                    // Bend down into a bass pulse.
                    let bend = phase + 20.0 * age / (age + 0.03);
                    0.06 * (bend.sin() + 0.42 * (2.0 * bend).sin())
                } else {
                    // The metallic overtone decays first, leaving a soft ringing tail.
                    0.036 * (phase.sin() + 0.23 * fade * fade * (2.73 * phase).sin())
                };
                mix[0] += env * value * (1.0 - note.pan);
                mix[1] += env * value * (1.0 + note.pan);
                true
            });
            mix.map(|x| (0.20 * (5.0 * x).tanh()) as f32)
        }
    }

    #[test]
    fn overlapping_cues_stay_quiet_and_expire() {
        let mut synth = Synth::new();
        for _ in 0..10 {
            synth.trigger(Cue::Hit);
            synth.trigger(Cue::Catch(u32::MAX));
            synth.trigger(Cue::Win);
        }
        let mut peak = 0.0f32;
        for _ in 0..24_000 {
            for sample in synth.frame(1.0 / 8000.0) {
                assert!(sample.abs() <= 0.2);
                peak = peak.max(sample.abs());
            }
        }
        assert!(peak > 0.03);
        assert!(synth.notes.is_empty());
    }
}
