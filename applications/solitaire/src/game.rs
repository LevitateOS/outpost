// Piles in display order within each group. Cards are bottom to top.
pub const WASTE: usize = 11;
pub const STOCK: usize = 12;
pub const HOME: std::ops::Range<usize> = 7..11;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Mode {
    pub three: bool,
    pub vegas: bool,
}
impl Mode {
    pub fn index(self) -> usize {
        self.three as usize + 2 * self.vegas as usize
    }
    pub fn count(self) -> usize {
        if self.three { 3 } else { 1 }
    }
}
pub fn suit(c: u8) -> usize {
    usize::from(c / 13)
}
pub fn rank(c: u8) -> u8 {
    c % 13 + 1
}
pub fn red(c: u8) -> bool {
    suit(c) % 2 == 1
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick(pub usize, pub usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Draw,
    Move(Pick, usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub piles: [Vec<u8>; 13],
    pub hidden: [usize; 7],
    pub pass: usize,
    pub mode: Mode,
}
impl Board {
    pub fn deal(deck: &[u8], mode: Mode) -> Self {
        let mut piles: [Vec<u8>; 13] = Default::default();
        piles[STOCK] = deck.to_vec();
        for i in 0..7 {
            for j in i..7 {
                let c = piles[STOCK].pop().unwrap();
                piles[j].push(c);
            }
        }
        Self {
            piles,
            hidden: [0, 1, 2, 3, 4, 5, 6],
            pass: 1,
            mode,
        }
    }
    pub fn home(&self) -> usize {
        self.piles[HOME].iter().map(Vec::len).sum()
    }
    pub fn won(&self) -> bool {
        self.home() == 52
    }
    pub fn balance(&self) -> i32 {
        self.home() as i32 * 5 - 52
    }
    pub fn top(&self, p: usize) -> Option<Pick> {
        Some(Pick(p, self.piles.get(p)?.len().checked_sub(1)?))
    }
    pub fn selectable(&self, s: Pick) -> bool {
        let Pick(p, i) = s;
        p < WASTE + 1
            && i < self.piles[p].len()
            && if p < 7 {
                i >= self.hidden[p]
            } else {
                self.top(p) == Some(s)
            }
    }
    pub fn legal(&self, a: Action) -> bool {
        let Action::Move(s @ Pick(p, i), d) = a else {
            return !self.piles[STOCK].is_empty()
                || (!self.piles[WASTE].is_empty()
                    && (!self.mode.vegas || self.pass < self.mode.count()));
        };
        if !self.selectable(s) || p == d || d >= WASTE {
            return false;
        }
        let c = self.piles[p][i];
        if d >= 7 {
            return d == 7 + suit(c)
                && self.top(p) == Some(s)
                && rank(c) as usize == self.piles[d].len() + 1;
        }
        self.piles[d].last().map_or(rank(c) == 13, |&t| {
            red(t) != red(c) && rank(t) == rank(c) + 1
        })
    }
    pub fn apply(&mut self, a: Action) -> bool {
        if !self.legal(a) {
            return false;
        }
        match a {
            Action::Draw if self.piles[STOCK].is_empty() => {
                self.pass += 1;
                self.piles.swap(STOCK, WASTE);
                self.piles[STOCK].reverse();
            }
            Action::Draw => {
                for _ in 0..self.mode.count() {
                    if let Some(c) = self.piles[STOCK].pop() {
                        self.piles[WASTE].push(c)
                    }
                }
            }
            Action::Move(Pick(p, i), d) => {
                let cards = self.piles[p].split_off(i);
                self.piles[d].extend(cards);
                if p < 7 && i > 0 && i == self.hidden[p] {
                    self.hidden[p] -= 1;
                }
            }
        }
        true
    }
    pub fn foundation(&self, s: Pick) -> Option<Action> {
        HOME.map(|d| Action::Move(s, d)).find(|&a| self.legal(a))
    }
    pub fn hint(&self) -> Option<Action> {
        let mut fallback = None;
        for p in (0..7).chain([WASTE]) {
            let Some(top) = self.top(p) else { continue };
            if let Some(a) = self.foundation(top) {
                return Some(a);
            }
            let start = if p == WASTE { top.1 } else { self.hidden[p] };
            for i in start..=top.1 {
                for d in 0..7 {
                    let a = Action::Move(Pick(p, i), d);
                    if self.legal(a) && !(i == 0 && p < 7 && self.piles[d].is_empty()) {
                        if p == WASTE || i == start {
                            return Some(a);
                        }
                        fallback = Some(a);
                    }
                }
            }
        }
        fallback.or_else(|| self.legal(Action::Draw).then_some(Action::Draw))
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Record {
    pub played: u64,
    pub wins: u64,
    pub best: u64,
    pub fewest: u64,
}
pub struct Game {
    pub board: Board,
    pub seconds: u64,
    pub records: [Record; 4],
    pub alternate: bool,
    pub muted: bool,
    deck: Vec<u8>,
    history: Vec<(Board, Action)>,
}
impl Game {
    pub fn new(mode: Mode) -> Self {
        let mut deck: Vec<_> = (0..52).collect();
        fastrand::shuffle(&mut deck);
        Self {
            board: Board::deal(&deck, mode),
            deck,
            history: vec![],
            seconds: 0,
            records: Default::default(),
            alternate: false,
            muted: false,
        }
    }
    pub fn reset(&mut self, mode: Mode) {
        *self = Self {
            records: self.records,
            alternate: self.alternate,
            muted: self.muted,
            ..Self::new(mode)
        }
    }
    pub fn moves(&self) -> usize {
        self.history.len()
    }
    pub fn play(&mut self, a: Action) -> bool {
        if self.board.won() || !self.board.legal(a) {
            return false;
        }
        let mut next = self.board.clone();
        next.apply(a);
        self.history
            .push((std::mem::replace(&mut self.board, next), a));
        let moves = self.moves() as u64;
        let r = &mut self.records[self.board.mode.index()];
        if moves == 1 {
            r.played = r.played.saturating_add(1)
        }
        if self.board.won() {
            r.wins = r.wins.saturating_add(1);
            let t = self.seconds.max(1);
            if r.best == 0 || t < r.best {
                r.best = t
            }
            if r.fewest == 0 || moves < r.fewest {
                r.fewest = moves
            }
        }
        true
    }
    pub fn undo(&mut self) {
        if !self.board.won()
            && let Some((b, _)) = self.history.pop()
        {
            self.board = b;
            if self.history.is_empty() {
                let r = &mut self.records[self.board.mode.index()];
                r.played = r.played.saturating_sub(1)
            }
        }
    }
    // Replay only validated actions so malformed saves cannot create illegal stacks.
    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut s = format!(
            "S1 {} {} {} {}\n",
            self.board.mode.index(),
            self.seconds,
            self.alternate as u8,
            self.muted as u8
        );
        for r in self.records {
            writeln!(s, "{} {} {} {}", r.played, r.wins, r.best, r.fewest).unwrap()
        }
        for c in &self.deck {
            write!(s, "{c} ").unwrap()
        }
        for (_, a) in &self.history {
            match a {
                Action::Draw => s.push_str("D "),
                Action::Move(Pick(p, i), d) => write!(s, "{p} {i} {d} ").unwrap(),
            }
        }
        s
    }
    pub fn decode(s: &str) -> Option<Self> {
        let mut t = s.split_whitespace();
        if t.next()? != "S1" {
            return None;
        }
        let mode = t.next()?.parse::<u8>().ok()?;
        if mode > 3 {
            return None;
        }
        let mut g = Self::new(Mode {
            three: mode & 1 != 0,
            vegas: mode >= 2,
        });
        g.seconds = t.next()?.parse().ok()?;
        g.alternate = t.next()? == "1";
        g.muted = t.next()? == "1";
        let mut records = [Record::default(); 4];
        for r in &mut records {
            r.played = t.next()?.parse().ok()?;
            r.wins = t.next()?.parse().ok()?;
            r.best = t.next()?.parse().ok()?;
            r.fewest = t.next()?.parse().ok()?;
        }
        let mut seen = [false; 52];
        for c in &mut g.deck {
            *c = t.next()?.parse().ok()?;
            if std::mem::replace(seen.get_mut(*c as usize)?, true) {
                return None;
            }
        }
        g.board = Board::deal(&g.deck, g.board.mode);
        for _ in 0..=20000 {
            let Some(p) = t.next() else {
                g.records = records;
                return Some(g);
            };
            let a = if p == "D" {
                Action::Draw
            } else {
                Action::Move(
                    Pick(p.parse().ok()?, t.next()?.parse().ok()?),
                    t.next()?.parse().ok()?,
                )
            };
            if !g.play(a) {
                return None;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{Draw, Move};
    fn deal(three: bool, vegas: bool) -> Board {
        Board::deal(&(0..52).collect::<Vec<_>>(), Mode { three, vegas })
    }
    #[test]
    fn initial_layout() {
        let b = deal(false, false);
        assert_eq!(b.piles[STOCK].len(), 24);
        for i in 0..7 {
            assert_eq!(b.piles[i].len(), i + 1);
            assert_eq!(b.hidden[i], i)
        }
        assert!(!b.selectable(Pick(6, 5)));
        assert!(b.selectable(Pick(6, 6)));
        assert_eq!(b.piles.iter().map(Vec::len).sum::<usize>(), 52);
    }
    #[test]
    fn stock_order_partial_hand_and_recycle() {
        let mut b = deal(true, false);
        b.piles[STOCK].pop();
        for _ in 0..8 {
            assert!(b.apply(Draw))
        }
        assert_eq!(b.piles[WASTE], (0..23).rev().collect::<Vec<_>>());
        assert!(!b.selectable(Pick(WASTE, 21)));
        assert!(b.apply(Draw));
        assert!(b.apply(Draw));
        assert_eq!(b.piles[WASTE], vec![22, 21, 20]);
    }
    #[test]
    fn vegas_limits_and_classic_unlimited() {
        for three in [true, false] {
            for vegas in [true, false] {
                let mut b = deal(three, vegas);
                for pass in 1..=5 {
                    for _ in 0..24 / b.mode.count() {
                        assert!(b.apply(Draw))
                    }
                    assert_eq!(pass, b.pass);
                    if vegas && pass == b.mode.count() {
                        assert!(!b.apply(Draw));
                        break;
                    }
                    assert!(b.apply(Draw))
                }
            }
        }
    }
    #[test]
    fn stacks_reveal_and_kings_only() {
        let mut b = deal(false, false);
        b.piles[0] = vec![9];
        b.piles[1] = vec![3, 21, 7];
        b.piles[2].clear();
        b.hidden[2] = 0;
        assert!(!b.apply(Move(Pick(1, 0), 0)));
        assert!(!b.apply(Move(Pick(1, 1), 2)));
        assert!(!b.apply(Move(Pick(1, 2), 0)));
        assert!(b.apply(Move(Pick(1, 1), 0)));
        assert_eq!(b.piles[0], [9, 21, 7]);
        assert_eq!(b.hidden[1], 0);
        b.piles[1] = vec![12];
        assert!(b.apply(Move(Pick(1, 0), 2)));
    }
    #[test]
    fn balance_tracks_foundation_withdrawals() {
        let mut b = deal(false, true);
        b.piles[0] = vec![0];
        b.piles[1] = vec![14];
        b.hidden[1] = 0;
        assert_eq!(b.balance(), -52);
        assert!(!b.apply(Move(Pick(0, 0), 8)));
        assert!(b.apply(Move(Pick(0, 0), 7)));
        assert_eq!(b.balance(), -47);
        assert!(b.apply(Move(Pick(7, 0), 1)));
        assert_eq!(b.balance(), -52);
        assert!(b.apply(Move(Pick(1, 1), 7)));
        assert_eq!(b.balance(), -47)
    }
    #[test]
    fn save_roundtrip_undo_and_corruption() {
        let mut g = Game::new(Mode {
            three: true,
            vegas: true,
        });
        g.alternate = true;
        g.seconds = 91;
        for _ in 0..8 {
            assert!(g.play(Draw))
        }
        let before = g.encode();
        assert!(g.play(Draw));
        let mut restored = Game::decode(&g.encode()).unwrap();
        assert_eq!(restored.board, g.board);
        restored.undo();
        assert_eq!(restored.encode(), before);
        assert!(Game::decode(&(before.clone() + " 999 0 0")).is_none());
        assert!(Game::decode(&before[..16]).is_none());
        g.deck[0] = g.deck[1];
        assert!(Game::decode(&g.encode()).is_none());
    }
    #[test]
    fn all_four_modes_play_to_completion() {
        for three in [false, true] {
            for vegas in [false, true] {
                let mode = Mode { three, vegas };
                let mut g = Game::new(mode);
                // Assign the top seven ranks of each suit to the stock in playable packets.
                let mut stock: Vec<u8> = (0..52).filter(|&c| rank(c) > 7).collect();
                for hand in stock.chunks_mut(mode.count()) {
                    hand.reverse()
                }
                stock.reverse();
                let mut low = (0..52).filter(|&c| rank(c) <= 7);
                let cols: Vec<Vec<_>> = (1..=7).map(|n| low.by_ref().take(n).collect()).collect();
                for i in (0..7).rev() {
                    for j in (i..7).rev() {
                        stock.push(cols[j][j - i])
                    }
                }
                g.deck = stock;
                g.board = Board::deal(&g.deck, mode);
                for p in 0..7 {
                    for i in (0..=p).rev() {
                        let a = g.board.foundation(Pick(p, i)).unwrap();
                        assert!(g.play(a))
                    }
                }
                while !g.board.won() {
                    assert!(g.play(Draw));
                    for _ in 0..mode.count() {
                        let top = g.board.top(WASTE).unwrap();
                        assert!(g.play(g.board.foundation(top).unwrap()))
                    }
                }
                assert_eq!(g.board.balance(), 208);
                assert_eq!(g.records[mode.index()].wins, 1);
                assert!(!g.play(Draw));
                g.undo();
                assert!(g.board.won());
                let r = Game::decode(&g.encode()).unwrap();
                assert_eq!(r.records, g.records);
                assert!(r.board.won());
                g.reset(mode);
                assert_eq!(g.records, r.records);
                assert_eq!(g.moves(), 0)
            }
        }
    }
    #[test]
    fn hints_preserve_every_card() {
        for seed in 0..40 {
            let mut cards: Vec<u8> = (0..52).collect();
            fastrand::Rng::with_seed(seed).shuffle(&mut cards);
            let mut b = Board::deal(
                &cards,
                Mode {
                    three: seed % 2 == 0,
                    vegas: true,
                },
            );
            for _ in 0..150 {
                let Some(a) = b.hint() else { break };
                assert!(b.apply(a));
                let mut all: Vec<u8> = b.piles.iter().flatten().copied().collect();
                all.sort();
                assert_eq!(all, (0..52).collect::<Vec<_>>());
                for p in 0..7 {
                    for pair in b.piles[p][b.hidden[p]..].windows(2) {
                        assert_ne!(red(pair[0]), red(pair[1]));
                        assert_eq!(rank(pair[0]), rank(pair[1]) + 1)
                    }
                }
            }
        }
    }
}
