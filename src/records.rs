use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Records {
    pub best: u32,
    pub haul: u32,
    pub wins: u32,
    daily: (u64, u32),
}

fn directory() -> Option<PathBuf> {
    let path = |key| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = path("SILKWAKE_HOME") {
        return Some(dir);
    }
    let root = if cfg!(windows) {
        path("LOCALAPPDATA")?
    } else if cfg!(target_os = "macos") {
        path("HOME")?.join("Library/Application Support")
    } else {
        path("XDG_STATE_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| path("HOME").map(|p| p.join(".local/state")))?
    };
    Some(root.join("silkwake"))
}

impl Records {
    pub fn load() -> Self {
        directory()
            .and_then(|dir| Self::read(&dir))
            .unwrap_or_default()
    }

    fn read(dir: &Path) -> Option<Self> {
        let raw = fs::read_to_string(dir.join("records")).ok()?;
        let mut fields = raw.split_whitespace();
        let records = Self {
            best: fields.next()?.parse().ok()?,
            haul: fields.next()?.parse().ok()?,
            wins: fields.next()?.parse().ok()?,
            daily: (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?),
        };
        fields.next().is_none().then_some(records)
    }

    pub fn daily_best(&self, day: u64) -> u32 {
        if self.daily.0 == day {
            self.daily.1
        } else {
            0
        }
    }

    pub fn record(&mut self, score: u32, haul: u32, win: bool, day: Option<u64>) -> bool {
        self.finish(directory().as_deref(), score, haul, win, day)
    }

    fn finish(
        &mut self,
        dir: Option<&Path>,
        score: u32,
        haul: u32,
        win: bool,
        day: Option<u64>,
    ) -> bool {
        // Serialize the whole read-merge-write across overlapping sessions.
        let lock = dir.and_then(|dir| {
            fs::create_dir_all(dir).ok()?;
            let file = fs::File::options()
                .write(true)
                .create(true)
                .truncate(false)
                .open(dir.join("records.lock"))
                .ok()?;
            file.lock().ok()?;
            Some(file)
        });
        let disk = dir.and_then(Self::read).unwrap_or_default();
        self.best = self.best.max(disk.best).max(score);
        self.haul = self.haul.max(disk.haul).max(haul);
        self.wins = self.wins.max(disk.wins).saturating_add(u32::from(win));
        // Compare days first, then scores. A late finish can't roll the day back.
        self.daily = self.daily.max(disk.daily);
        if let Some(day) = day {
            self.daily = self.daily.max((day, score));
        }
        lock.is_some() && dir.is_some_and(|dir| self.save(dir).is_ok())
    }

    fn save(&self, dir: &Path) -> io::Result<()> {
        let tmp = dir.join(format!("records.{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&tmp)?;
        let result = writeln!(
            file,
            "{} {} {} {} {}",
            self.best, self.haul, self.wins, self.daily.0, self.daily.1
        );
        drop(file);
        let result = result.and_then(|()| fs::rename(&tmp, dir.join("records")));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_keep_independent_maxima_and_count_victories() {
        let dir = env::temp_dir().join(format!("silkwake-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("records"), "15 incomplete").unwrap();
        assert!(Records::read(&dir).is_none());
        let mut a = Records::default();
        let mut b = Records::default();
        assert!(a.finish(Some(&dir), 500, 3, true, Some(1)));
        assert!(b.finish(Some(&dir), 100, 4, true, Some(2)));
        assert!(a.finish(Some(&dir), 200, 2, false, Some(1)));
        assert_eq!(Records::read(&dir).unwrap().daily_best(2), 100);
        assert!(a.finish(Some(&dir), 150, 1, false, Some(2)));
        assert!(b.finish(Some(&dir), 140, 1, false, Some(2)));
        assert!(b.finish(Some(&dir), 490, 1, false, None));
        assert_eq!(b.daily_best(2), 150);
        assert_eq!(b.daily_best(3), 0);
        assert_eq!(
            Records::read(&dir).unwrap(),
            Records {
                best: 500,
                haul: 4,
                wins: 2,
                daily: (2, 150),
            }
        );
        fs::remove_file(dir.join("records")).unwrap();
        fs::remove_file(dir.join("records.lock")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn unsaved_records_remain_visible() {
        let mut r = Records {
            wins: u32::MAX,
            ..Records::default()
        };
        assert!(!r.finish(None, 75, 3, true, Some(23)));
        assert_eq!(r.daily_best(23), 75);
        assert_eq!((r.best, r.haul, r.wins), (75, 3, u32::MAX));
    }
}
