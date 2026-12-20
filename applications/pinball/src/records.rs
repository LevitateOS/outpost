use std::{fs, io, path::Path};

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Records {
    pub best: u64,
    pub completed: u64,
    pub points: u64,
}

impl Records {
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid pinball records");
        let mut words = text.split_whitespace();
        if words.next() != Some("v1") {
            return Err(invalid());
        }
        let mut number = || {
            words
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or_else(invalid)
        };
        Ok(Self {
            best: number()?,
            completed: number()?,
            points: number()?,
        })
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        fs::write(
            &tmp,
            format!("v1 {} {} {}\n", self.best, self.completed, self.points),
        )?;
        fs::rename(tmp, path)
    }

    // Called once on transition to game over. Restarts keep the high score
    // but do not count abandoned games toward the average.
    pub fn finish(&mut self, score: u64) {
        self.best = self.best.max(score);
        self.completed = self.completed.saturating_add(1);
        self.points = self.points.saturating_add(score);
    }
}

#[test]
fn scores_survive_restart_and_lower_finishes() {
    let root = std::env::temp_dir().join(format!("pinball-records-{}", std::process::id()));
    let path = root.join("records");
    let mut records = Records::load(&path).unwrap();
    records.finish(12345);
    records.save(&path).unwrap();
    let mut restored = Records::load(&path).unwrap();
    restored.finish(2000);
    restored.save(&path).unwrap();
    assert_eq!(
        Records::load(&path).unwrap(),
        Records {
            best: 12345,
            completed: 2,
            points: 14345
        }
    );
    fs::write(&path, "v1 0").unwrap();
    assert!(Records::load(&path).is_err());
    fs::remove_dir_all(root).unwrap();
}
