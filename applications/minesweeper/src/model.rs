use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub width: usize,
    pub height: usize,
    pub mines: usize,
}

pub const BEGINNER: Preset = Preset {
    name: "Beginner",
    width: 9,
    height: 9,
    mines: 10,
};
pub const INTERMEDIATE: Preset = Preset {
    name: "Intermediate",
    width: 16,
    height: 16,
    mines: 40,
};
pub const EXPERT: Preset = Preset {
    name: "Expert",
    width: 30,
    height: 16,
    mines: 99,
};
pub const PRESETS: [Preset; 3] = [BEGINNER, INTERMEDIATE, EXPERT];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cell {
    pub mine: bool,
    pub revealed: bool,
    pub flagged: bool,
    pub adjacent: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Generation {
    LogicSolvable,
    ClassicRandom,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Game {
    preset: Preset,
    cells: Vec<Cell>,
    status: Status,
    generation: Generation,
    generated: bool,
    seed: u64,
    elapsed_secs: u64,
}

impl Game {
    pub fn new(preset: Preset, generation: Generation, seed: u64) -> Self {
        Self {
            preset,
            cells: vec![Cell::default(); preset.width * preset.height],
            status: Status::Ready,
            generation,
            generated: false,
            seed,
            elapsed_secs: 0,
        }
    }

    pub fn new_random(preset: Preset, generation: Generation) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |duration| duration.as_nanos() as u64);
        Self::new(preset, generation, seed)
    }

    pub const fn preset(&self) -> Preset {
        self.preset
    }
    pub const fn status(&self) -> Status {
        self.status
    }
    pub const fn generation(&self) -> Generation {
        self.generation
    }
    pub const fn elapsed_secs(&self) -> u64 {
        self.elapsed_secs
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
    pub fn cell(&self, x: usize, y: usize) -> Option<Cell> {
        self.index(x, y).map(|i| self.cells[i])
    }
    pub fn flags(&self) -> usize {
        self.cells.iter().filter(|cell| cell.flagged).count()
    }
    pub fn mines_remaining(&self) -> isize {
        self.preset.mines as isize - self.flags() as isize
    }
    pub fn is_generated(&self) -> bool {
        self.generated
    }

    pub fn tick(&mut self) {
        if self.status == Status::Playing {
            self.elapsed_secs = self.elapsed_secs.saturating_add(1);
        }
    }

    pub fn reveal(&mut self, x: usize, y: usize) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        if matches!(self.status, Status::Won | Status::Lost) || self.cells[index].flagged {
            return false;
        }
        if !self.generated {
            self.generate(index);
            self.status = Status::Playing;
        }
        if self.cells[index].revealed {
            return self.chord(x, y);
        }
        if self.cells[index].mine {
            self.cells[index].revealed = true;
            self.status = Status::Lost;
            self.reveal_mines();
            return true;
        }
        self.flood(index);
        self.finish_if_won();
        true
    }

    pub fn toggle_flag(&mut self, x: usize, y: usize) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        if matches!(self.status, Status::Won | Status::Lost) || self.cells[index].revealed {
            return false;
        }
        self.cells[index].flagged = !self.cells[index].flagged;
        true
    }

    pub fn chord(&mut self, x: usize, y: usize) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        let cell = self.cells[index];
        if !cell.revealed || cell.adjacent == 0 || matches!(self.status, Status::Won | Status::Lost)
        {
            return false;
        }
        let neighbors = self.neighbors(index);
        if neighbors.iter().filter(|&&i| self.cells[i].flagged).count() != cell.adjacent as usize {
            return false;
        }
        let mut changed = false;
        for neighbor in neighbors {
            if self.cells[neighbor].flagged || self.cells[neighbor].revealed {
                continue;
            }
            changed = true;
            if self.cells[neighbor].mine {
                self.cells[neighbor].revealed = true;
                self.status = Status::Lost;
                self.reveal_mines();
                return true;
            }
            self.flood(neighbor);
        }
        self.finish_if_won();
        changed
    }

    fn generate(&mut self, safe: usize) {
        let mut attempt = 0_u64;
        loop {
            self.place_candidate(
                safe,
                self.seed
                    .wrapping_add(attempt.wrapping_mul(0x9e3779b97f4a7c15)),
            );
            if self.generation == Generation::ClassicRandom
                || solve_layout(self.preset, &self.cells, safe)
            {
                break;
            }
            attempt = attempt.wrapping_add(1);
        }
        self.generated = true;
    }

    fn place_candidate(&mut self, safe: usize, seed: u64) {
        self.cells.fill(Cell::default());
        let mut candidates: Vec<usize> = (0..self.cells.len()).filter(|&i| i != safe).collect();
        let mut rng = SplitMix64(seed);
        for i in (1..candidates.len()).rev() {
            let j = rng.next_usize(i + 1);
            candidates.swap(i, j);
        }
        for &index in candidates.iter().take(self.preset.mines) {
            self.cells[index].mine = true;
        }
        for index in 0..self.cells.len() {
            self.cells[index].adjacent = self
                .neighbors(index)
                .iter()
                .filter(|&&i| self.cells[i].mine)
                .count() as u8;
        }
    }

    fn finish_if_won(&mut self) {
        if self.cells.iter().all(|cell| cell.mine || cell.revealed) {
            self.status = Status::Won;
            for cell in &mut self.cells {
                if cell.mine {
                    cell.flagged = true;
                }
            }
        }
    }

    fn reveal_mines(&mut self) {
        for cell in &mut self.cells {
            if cell.mine {
                cell.revealed = true;
            }
        }
    }

    fn flood(&mut self, start: usize) {
        let mut pending = vec![start];
        while let Some(index) = pending.pop() {
            if self.cells[index].revealed || self.cells[index].flagged || self.cells[index].mine {
                continue;
            }
            self.cells[index].revealed = true;
            if self.cells[index].adjacent == 0 {
                pending.extend(
                    self.neighbors(index)
                        .into_iter()
                        .filter(|&i| !self.cells[i].revealed),
                );
            }
        }
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.preset.width && y < self.preset.height).then_some(y * self.preset.width + x)
    }

    fn neighbors(&self, index: usize) -> Vec<usize> {
        neighbors(self.preset, index)
    }

    pub fn from_parts(
        preset: Preset,
        generation: Generation,
        seed: u64,
        status: Status,
        elapsed_secs: u64,
        cells: Vec<Cell>,
    ) -> Option<Self> {
        if cells.len() != preset.width * preset.height {
            return None;
        }
        let mine_count = cells.iter().filter(|cell| cell.mine).count();
        let generated = mine_count == preset.mines;
        if !generated && !(status == Status::Ready && mine_count == 0) {
            return None;
        }
        Some(Self {
            preset,
            cells,
            status,
            generation,
            generated,
            seed,
            elapsed_secs,
        })
    }
}

fn neighbors(preset: Preset, index: usize) -> Vec<usize> {
    let x = index % preset.width;
    let y = index / preset.width;
    let mut result = Vec::with_capacity(8);
    for dy in -1_i32..=1 {
        for dx in -1_i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx >= 0 && ny >= 0 && nx < preset.width as i32 && ny < preset.height as i32 {
                result.push(ny as usize * preset.width + nx as usize);
            }
        }
    }
    result
}

fn solve_layout(preset: Preset, cells: &[Cell], opening: usize) -> bool {
    let mut safe = BTreeSet::new();
    safe.insert(opening);
    let mut mines = BTreeSet::new();
    let mut revealed = BTreeSet::new();
    loop {
        let before = (safe.len(), mines.len(), revealed.len());
        let queued: Vec<_> = safe.iter().copied().collect();
        for index in queued {
            if cells[index].mine {
                return false;
            }
            let mut flood = vec![index];
            while let Some(item) = flood.pop() {
                if !revealed.insert(item) {
                    continue;
                }
                if cells[item].adjacent == 0 {
                    for n in neighbors(preset, item) {
                        if !cells[n].mine {
                            safe.insert(n);
                            flood.push(n);
                        }
                    }
                }
            }
        }
        let mut constraints = Vec::<(BTreeSet<usize>, usize)>::new();
        for &index in &revealed {
            let around = neighbors(preset, index);
            let known = around.iter().filter(|i| mines.contains(*i)).count();
            let unknown: BTreeSet<_> = around
                .into_iter()
                .filter(|i| !revealed.contains(i) && !mines.contains(i))
                .collect();
            let remaining = cells[index].adjacent as usize;
            if remaining < known {
                return false;
            }
            let count = remaining - known;
            if !unknown.is_empty() {
                if count == 0 {
                    safe.extend(unknown.iter().copied());
                } else if count == unknown.len() {
                    mines.extend(unknown.iter().copied());
                }
                constraints.push((unknown, count));
            }
        }
        let snapshot = constraints.clone();
        for (a, ac) in &snapshot {
            for (b, bc) in &snapshot {
                if a != b && a.is_subset(b) && bc >= ac {
                    let difference: BTreeSet<_> = b.difference(a).copied().collect();
                    let count = bc - ac;
                    if count == 0 {
                        safe.extend(difference);
                    } else if count == difference.len() {
                        mines.extend(difference);
                    }
                }
            }
        }
        if revealed.len() + mines.len() == cells.len() {
            return mines.len() == preset.mines;
        }
        if before == (safe.len(), mines.len(), revealed.len()) {
            return false;
        }
    }
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn next_usize(&mut self, upper: usize) -> usize {
        (self.next() % upper as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_are_classic() {
        assert_eq!(
            (BEGINNER.width, BEGINNER.height, BEGINNER.mines),
            (9, 9, 10)
        );
        assert_eq!(
            (INTERMEDIATE.width, INTERMEDIATE.height, INTERMEDIATE.mines),
            (16, 16, 40)
        );
        assert_eq!((EXPERT.width, EXPERT.height, EXPERT.mines), (30, 16, 99));
    }

    #[test]
    fn first_reveal_is_safe_and_logic_boards_are_solved_by_contract() {
        for preset in PRESETS {
            for seed in 0..24 {
                let mut game = Game::new(preset, Generation::LogicSolvable, seed);
                let x = seed as usize % preset.width;
                let y = seed as usize % preset.height;
                assert!(game.reveal(x, y));
                let opening = y * preset.width + x;
                assert!(!game.cells[opening].mine);
                assert!(solve_layout(preset, &game.cells, opening));
                assert_eq!(
                    game.cells.iter().filter(|cell| cell.mine).count(),
                    preset.mines
                );
            }
        }
    }

    #[test]
    fn same_seed_and_opening_are_deterministic() {
        let mut a = Game::new(INTERMEDIATE, Generation::LogicSolvable, 42);
        let mut b = Game::new(INTERMEDIATE, Generation::LogicSolvable, 42);
        a.reveal(5, 5);
        b.reveal(5, 5);
        assert_eq!(a, b);
    }

    #[test]
    fn flags_change_remaining_count_without_revealing() {
        let mut game = Game::new(BEGINNER, Generation::ClassicRandom, 5);
        assert!(game.toggle_flag(1, 1));
        assert_eq!(game.mines_remaining(), 9);
        assert!(game.toggle_flag(1, 1));
        assert_eq!(game.mines_remaining(), 10);
    }

    #[test]
    fn tick_only_advances_active_games() {
        let mut game = Game::new(BEGINNER, Generation::ClassicRandom, 5);
        game.tick();
        assert_eq!(game.elapsed_secs(), 0);
        game.reveal(0, 0);
        game.tick();
        assert_eq!(game.elapsed_secs(), 1);
    }

    #[test]
    fn classic_random_is_first_click_safe() {
        for seed in 0..32 {
            let mut game = Game::new(EXPERT, Generation::ClassicRandom, seed);
            assert!(game.reveal(15, 8));
            assert!(!game.cell(15, 8).unwrap().mine);
        }
    }

    #[test]
    fn revealing_a_mine_loses_and_reveals_all_mines() {
        let preset = Preset {
            name: "Test",
            width: 2,
            height: 2,
            mines: 1,
        };
        let cells = vec![
            Cell {
                mine: true,
                adjacent: 0,
                ..Cell::default()
            },
            Cell {
                adjacent: 1,
                ..Cell::default()
            },
            Cell {
                adjacent: 1,
                ..Cell::default()
            },
            Cell {
                adjacent: 1,
                ..Cell::default()
            },
        ];
        let mut game = Game::from_parts(
            preset,
            Generation::ClassicRandom,
            1,
            Status::Playing,
            0,
            cells,
        )
        .unwrap();
        assert!(game.reveal(0, 0));
        assert_eq!(game.status(), Status::Lost);
        assert!(game.cell(0, 0).unwrap().revealed);
    }

    #[test]
    fn chord_reveals_neighbors_and_completes_a_board() {
        let preset = Preset {
            name: "Test",
            width: 2,
            height: 2,
            mines: 1,
        };
        let cells = vec![
            Cell {
                mine: true,
                flagged: true,
                adjacent: 0,
                ..Cell::default()
            },
            Cell {
                revealed: true,
                adjacent: 1,
                ..Cell::default()
            },
            Cell {
                adjacent: 1,
                ..Cell::default()
            },
            Cell {
                adjacent: 1,
                ..Cell::default()
            },
        ];
        let mut game = Game::from_parts(
            preset,
            Generation::ClassicRandom,
            1,
            Status::Playing,
            0,
            cells,
        )
        .unwrap();
        assert!(game.chord(1, 0));
        assert_eq!(game.status(), Status::Won);
        assert!(game.cells().iter().all(|cell| cell.mine || cell.revealed));
    }
}
