use crate::model::{Cell, Game, Generation, PRESETS, Status};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Records {
    pub times: [Option<u64>; 3],
    pub wins: [u64; 3],
    pub losses: [u64; 3],
}

impl Records {
    // Called only by a successful action, never on refresh or resume.
    pub fn finish(&mut self, index: usize, status: Status, seconds: u64) -> bool {
        match status {
            Status::Won => {
                self.wins[index] = self.wins[index].saturating_add(1);
                return self.record(index, seconds);
            }
            Status::Lost => self.losses[index] = self.losses[index].saturating_add(1),
            _ => {}
        }
        false
    }

    pub fn record(&mut self, preset_index: usize, seconds: u64) -> bool {
        let Some(slot) = self.times.get_mut(preset_index) else {
            return false;
        };
        if slot.is_none_or(|best| seconds < best) {
            *slot = Some(seconds);
            true
        } else {
            false
        }
    }
}

fn parse_best(value: &str) -> Option<Records> {
    let mut parts = value.trim().split(';');
    let mut items = parts.next()?.split(',');
    let mut best = Records::default();
    for slot in &mut best.times {
        let item = items.next()?;
        if item != "-" {
            *slot = Some(item.parse().ok()?);
        }
    }
    // The original file contains only three times.
    for counts in [&mut best.wins, &mut best.losses] {
        if let Some(values) = parts.next() {
            let mut values = values.split(',');
            for slot in counts {
                *slot = values.next()?.parse().ok()?;
            }
        }
    }
    items.next().is_none().then_some(best)
}

fn merge_best(best: &mut Records, other: Records) {
    for (index, time) in other.times.into_iter().enumerate() {
        best.wins[index] = best.wins[index].max(other.wins[index]);
        best.losses[index] = best.losses[index].max(other.losses[index]);
        if let Some(seconds) = time {
            best.record(index, seconds);
        }
    }
}

// Recover the legacy best line even if its board cannot be resumed.
pub fn load_best(path: &Path) -> Records {
    let mut best = fs::read_to_string(path.with_extension("best"))
        .ok()
        .and_then(|s| parse_best(&s))
        .unwrap_or_default();
    if let Some(old) = fs::read_to_string(path)
        .ok()
        .and_then(|s| parse_best(s.lines().find_map(|line| line.strip_prefix("best="))?))
    {
        merge_best(&mut best, old);
    }
    best
}

pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("outpost/minesweeper")
}

pub fn save(path: &Path, game: &Game, preset_index: usize, best: &Records) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let generation = match game.generation() {
        Generation::LogicSolvable => "logic",
        Generation::ClassicRandom => "random",
    };
    let status = match game.status() {
        Status::Ready => "ready",
        Status::Playing => "playing",
        Status::Won => "won",
        Status::Lost => "lost",
    };
    let cells: String = game
        .cells()
        .iter()
        .map(|cell| {
            let mut value = if cell.mine { 1 } else { 0 };
            if cell.revealed {
                value |= 2;
            }
            if cell.flagged {
                value |= 4;
            }
            char::from_digit(value, 10).unwrap()
        })
        .collect();
    let mut records = load_best(path);
    merge_best(&mut records, best.clone());
    let best_values = records
        .times
        .iter()
        .map(|value| value.map_or("-".to_owned(), |v| v.to_string()))
        .collect::<Vec<_>>()
        .join(",");
    let counts = |values: [u64; 3]| values.map(|n| n.to_string()).join(",");
    let best_values = format!(
        "{best_values};{};{}",
        counts(records.wins),
        counts(records.losses)
    );
    let scores = path.with_extension("best");
    if fs::read_to_string(&scores).as_deref().ok() != Some(best_values.as_str()) {
        let tmp = path.with_extension("best.tmp");
        fs::write(&tmp, &best_values)?;
        fs::rename(tmp, scores)?;
    }
    let body = format!(
        "version=1\npreset={preset_index}\ngeneration={generation}\nseed={}\nstatus={status}\nelapsed={}\nbest={best_values}\ncells={cells}\n",
        game.seed(),
        game.elapsed_secs()
    );
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, body)?;
    fs::rename(temporary, path)
}

pub fn load(path: &Path) -> Option<(Game, usize, Records)> {
    let source = fs::read_to_string(path).ok()?;
    let value = |key: &str| {
        source
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key}=")))
    };
    if value("version")? != "1" {
        return None;
    }
    let preset_index: usize = value("preset")?.parse().ok()?;
    let preset = *PRESETS.get(preset_index)?;
    let generation = match value("generation")? {
        "logic" => Generation::LogicSolvable,
        "random" => Generation::ClassicRandom,
        _ => return None,
    };
    let seed = value("seed")?.parse().ok()?;
    let status = match value("status")? {
        "ready" => Status::Ready,
        "playing" => Status::Playing,
        "won" => Status::Won,
        "lost" => Status::Lost,
        _ => return None,
    };
    let elapsed = value("elapsed")?.parse().ok()?;
    let best = load_best(path);
    let encoded = value("cells")?;
    if encoded.chars().count() != preset.width * preset.height {
        return None;
    }
    let mut cells = Vec::with_capacity(encoded.len());
    for (index, character) in encoded.chars().enumerate() {
        let flags = character.to_digit(10)? as u8;
        if flags > 7 {
            return None;
        }
        let x = index % preset.width;
        let y = index / preset.width;
        cells.push(Cell {
            mine: flags & 1 != 0,
            revealed: flags & 2 != 0,
            flagged: flags & 4 != 0,
            adjacent: 0,
        });
        let _ = (x, y);
    }
    for index in 0..cells.len() {
        let x = index % preset.width;
        let y = index / preset.width;
        let mut count = 0;
        for dy in -1_i32..=1 {
            for dx in -1_i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx >= 0
                    && ny >= 0
                    && nx < preset.width as i32
                    && ny < preset.height as i32
                    && cells[ny as usize * preset.width + nx as usize].mine
                {
                    count += 1;
                }
            }
        }
        cells[index].adjacent = count;
    }
    let game = Game::from_parts(preset, generation, seed, status, elapsed, cells)?;
    Some((game, preset_index, best))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{BEGINNER, Generation};

    #[test]
    fn state_round_trips_and_corruption_fails_closed() {
        let root =
            std::env::temp_dir().join(format!("outpost-minesweeper-test-{}", std::process::id()));
        let path = root.join("state");
        let mut game = Game::new(BEGINNER, Generation::LogicSolvable, 11);
        game.reveal(4, 4);
        game.toggle_flag(0, 0);
        game.tick();
        let mut best = Records::default();
        best.record(0, 73);
        save(&path, &game, 0, &best).unwrap();
        assert_eq!(load(&path), Some((game, 0, best)));
        fs::write(&path, "broken").unwrap();
        assert_eq!(load(&path), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn scores_survive_stale_writes_and_unreadable_boards() {
        let root = std::env::temp_dir().join(format!("mine-records-{}", std::process::id()));
        let path = root.join("session.conf");
        fs::create_dir_all(&root).unwrap();
        fs::write(&path, "best=44,-,500\ncells=broken").unwrap();
        let game = Game::new(BEGINNER, Generation::LogicSolvable, 91);
        let expected = Records {
            times: [Some(44), Some(120), Some(500)],
            ..Default::default()
        };
        save(
            &path,
            &game,
            0,
            &Records {
                times: [Some(90), Some(120), None],
                ..Default::default()
            },
        )
        .unwrap();
        save(&path, &game, 0, &Records::default()).unwrap();
        assert_eq!(load(&path).unwrap().2, expected);
        fs::write(&path, "broken").unwrap();
        assert_eq!(load_best(&path), expected);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn results_survive_repeated_saves_and_a_new_board() {
        let root = std::env::temp_dir().join(format!("mine-results-{}", std::process::id()));
        let path = root.join("session.conf");
        let mut records = Records::default();
        assert!(records.finish(0, Status::Won, 50));
        assert!(!records.finish(0, Status::Won, 75));
        records.finish(1, Status::Lost, 10);
        let game = Game::new(BEGINNER, Generation::ClassicRandom, 123);
        save(&path, &game, 0, &records).unwrap();
        save(&path, &game, 0, &Records::default()).unwrap();
        let restored = load(&path).unwrap().2;
        assert_eq!(restored.wins, [2, 0, 0]);
        assert_eq!(restored.losses, [0, 1, 0]);
        assert_eq!(restored.times[0], Some(50));
        fs::remove_file(&path).unwrap();
        assert_eq!(load_best(&path), restored);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn best_times_only_improve() {
        let mut best = Records::default();
        assert!(best.record(1, 100));
        assert!(!best.record(1, 110));
        assert!(best.record(1, 90));
        assert_eq!(best.times[1], Some(90));
    }

    #[test]
    fn unstarted_game_preserves_best_times() {
        let root =
            std::env::temp_dir().join(format!("outpost-minesweeper-ready-{}", std::process::id()));
        let path = root.join("state");
        let game = Game::new(BEGINNER, Generation::LogicSolvable, 91);
        let mut best = Records::default();
        best.record(0, 44);
        save(&path, &game, 0, &best).unwrap();
        assert_eq!(load(&path), Some((game, 0, best)));
        let _ = fs::remove_dir_all(root);
    }
}
