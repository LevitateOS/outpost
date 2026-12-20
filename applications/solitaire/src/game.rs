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
    pub fn pass_limit(self) -> Option<usize> {
        (!self.three).then_some(3)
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
    // Only the most recent draw fans out. Older cards are exposed singly.
    fan_start: usize,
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
            fan_start: 0,
            hidden: [0, 1, 2, 3, 4, 5, 6],
            pass: 1,
            mode,
        }
    }
    pub fn waste_start(&self, index: usize) -> usize {
        self.fan_start.min(index)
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
                    && self.mode.pass_limit().is_none_or(|limit| self.pass < limit));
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
        self.apply_step(a, false)
    }
    // Old Classic saves may contain a fourth or later Draw 1 pass.
    // Reconstruct those turns for restore, redo and animation only.
    pub fn apply_recorded(&mut self, a: Action) -> bool {
        self.apply_step(a, true)
    }
    fn apply_step(&mut self, a: Action, recorded: bool) -> bool {
        let old_recycle = recorded
            && !self.mode.vegas
            && !self.mode.three
            && a == Action::Draw
            && self.piles[STOCK].is_empty()
            && !self.piles[WASTE].is_empty();
        if !old_recycle && !self.legal(a) {
            return false;
        }
        match a {
            Action::Draw if self.piles[STOCK].is_empty() => {
                self.pass += 1;
                self.fan_start = 0;
                self.piles.swap(STOCK, WASTE);
                self.piles[STOCK].reverse();
            }
            Action::Draw => {
                if self.mode.three {
                    self.fan_start = self.piles[WASTE].len();
                }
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
    fn home_move(&self) -> Option<Action> {
        (0..7)
            .chain([WASTE])
            .find_map(|p| self.foundation(self.top(p)?))
    }

    pub fn home_plan(&self, finish: bool) -> Vec<Action> {
        if finish
            && (!self.piles[STOCK].is_empty()
                || !self.piles[WASTE].is_empty()
                || self.hidden != [0; 7])
        {
            return Vec::new();
        }
        let mut b = self.clone();
        let mut plan = Vec::new();
        while let Some(action) = b.home_move() {
            b.apply(action);
            plan.push(action);
        }
        if finish && !b.won() {
            plan.clear()
        }
        plan
    }

    // Scan the remaining stock plus at most one full recycle. Without a
    // play from waste, further passes expose exactly the same cards.
    pub fn available_hint(&self) -> Option<Action> {
        if self.won() {
            return None;
        }
        let mut b = self.clone();
        let mut recycled = false;
        let mut drew = false;
        let mut best = None;
        let mut priority = 0;
        loop {
            for p in (0..=WASTE).filter(|&p| !drew || p == WASTE) {
                let Some(top) = b.top(p) else { continue };
                let start = if p < 7 { b.hidden[p] } else { top.1 };
                for i in start..=top.1 {
                    let from = Pick(p, i);
                    for d in 0..WASTE {
                        let a = Action::Move(from, d);
                        if !b.legal(a) || (p < 7 && i == 0 && d < 7 && b.piles[d].is_empty()) {
                            continue;
                        }
                        // A partial run just trades equivalent parents unless
                        // the exposed parent can immediately go home.
                        if p < 7 && d < 7 && i > start {
                            let parent = b.piles[p][i - 1];
                            if b.piles[7 + suit(parent)].len() + 1 != rank(parent) as usize {
                                continue;
                            }
                        }
                        let weight = if p < 7 && i == start && i > 0 {
                            7
                        } else if d >= 7 && rank(b.piles[p][i]) <= 2 {
                            6
                        } else if p == WASTE {
                            5
                        } else if d >= 7 {
                            4
                        } else if p < 7 {
                            3
                        } else {
                            1
                        };
                        if weight > priority {
                            best = Some(if drew { Action::Draw } else { a });
                            priority = weight;
                        }
                    }
                }
            }
            if b.piles[STOCK].is_empty() {
                if recycled {
                    break;
                }
                recycled = true;
            }
            if !b.apply(Action::Draw) {
                break;
            }
            drew = true;
        }
        best
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Record {
    pub played: u64,
    pub wins: u64,
    pub best: u64,
    pub fewest: u64,
    pub peak_home: Option<u8>,
}
struct Turn {
    before: Board,
    records: Record,
    steps: Vec<Action>,
}
// Preserve the two original saved table choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Emerald = 0,
    Midnight = 1,
    Charcoal = 2,
}

pub struct Game {
    pub board: Board,
    pub seconds: u64,
    pub records: [Record; 4],
    pub theme: Theme,
    pub muted: bool,
    deck: Vec<u8>,
    exclude_deal: bool,
    vegas_carry: i64,
    prior_streak: u64,
    history: Vec<Turn>,
    future: Vec<Vec<Action>>,
}
impl Game {
    pub fn new(mode: Mode) -> Self {
        let mut deck: Vec<_> = (0..52).collect();
        fastrand::shuffle(&mut deck);
        Self {
            board: Board::deal(&deck, mode),
            deck,
            exclude_deal: false,
            vegas_carry: 0,
            prior_streak: 0,
            history: vec![],
            future: vec![],
            seconds: 0,
            records: Default::default(),
            theme: Theme::Charcoal,
            muted: false,
        }
    }
    // Only bank a deal when leaving it. The active score follows undo/redo.
    pub fn vegas_balance(&self) -> i64 {
        if self.board.mode.vegas {
            self.vegas_carry
                .saturating_add(i64::from(self.board.balance()))
        } else {
            self.vegas_carry
        }
    }
    // Bank only when leaving the deal, so undo and redo cannot double-count.
    pub fn win_streak(&self) -> u64 {
        self.prior_streak
            .saturating_add(u64::from(self.board.won() && !self.exclude_deal))
    }
    fn next_streak(&self) -> u64 {
        if !self.history.is_empty() && !self.board.won() {
            0
        } else {
            self.win_streak()
        }
    }
    pub fn reset(&mut self, mode: Mode) {
        *self = Self {
            records: self.records,
            vegas_carry: self.vegas_balance(),
            prior_streak: self.next_streak(),
            theme: self.theme,
            muted: self.muted,
            ..Self::new(mode)
        }
    }
    pub fn replay(&mut self) {
        self.prior_streak = self.next_streak();
        self.vegas_carry = self.vegas_balance();
        self.board = Board::deal(&self.deck, self.board.mode);
        self.seconds = 0;
        self.exclude_deal = false;
        self.history.clear();
        self.future.clear();
    }
    pub fn last_turn(&self) -> Option<(&Board, &[Action])> {
        self.history.last().map(|t| (&t.before, t.steps.as_slice()))
    }
    // Do not count the active hand as a loss while the player is still playing.
    pub fn completed(&self) -> [Record; 4] {
        let mut all = self.records;
        if !self.board.won()
            && let Some(first) = self.history.first()
        {
            all[self.board.mode.index()] = first.records;
        }
        all
    }
    pub fn reset_stats(&mut self) {
        self.prior_streak = 0;
        self.records = Default::default();
        self.exclude_deal = self.board.won();
        for (i, t) in self.history.iter_mut().enumerate() {
            t.records = Record::default();
            t.records.played = u64::from(i > 0 && !self.exclude_deal);
        }
        self.records[self.board.mode.index()].played =
            u64::from(!self.exclude_deal && !self.history.is_empty());
    }
    pub fn moves(&self) -> usize {
        self.history.iter().map(|t| t.steps.len()).sum()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn play(&mut self, a: Action) -> bool {
        self.batch(vec![a])
    }
    pub fn batch(&mut self, steps: Vec<Action>) -> bool {
        if !self.perform(steps, Board::apply) {
            return false;
        }
        self.future.clear();
        true
    }
    fn perform(&mut self, steps: Vec<Action>, apply: fn(&mut Board, Action) -> bool) -> bool {
        let mut next = self.board.clone();
        if steps.is_empty() || !steps.iter().all(|&a| !next.won() && apply(&mut next, a)) {
            return false;
        }
        let records = self.records[self.board.mode.index()];
        let before = std::mem::replace(&mut self.board, next);
        self.history.push(Turn {
            before,
            records,
            steps,
        });
        if self.exclude_deal {
            return true;
        }
        let moves = if self.board.won() {
            self.moves() as u64
        } else {
            0
        };
        let r = &mut self.records[self.board.mode.index()];
        r.peak_home = Some(r.peak_home.unwrap_or(0).max(self.board.home() as u8));
        if self.history.len() == 1 {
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
        if let Some(turn) = self.history.pop() {
            self.board = turn.before;
            self.records[self.board.mode.index()] = turn.records;
            self.future.push(turn.steps);
        }
    }
    pub fn redo(&mut self) {
        if let Some(actions) = self.future.pop() {
            self.perform(actions, Board::apply_recorded);
        }
    }
    // Replay only validated actions so malformed saves cannot create illegal stacks.
    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut s = format!(
            "S6 {} {} {} {} {} {} {}\n",
            self.board.mode.index(),
            self.seconds,
            self.theme as u8,
            self.muted as u8,
            self.exclude_deal as u8,
            self.vegas_carry,
            self.prior_streak
        );
        // Store pre-deal records so undo after reopening also restores statistics.
        let mut records = self.records;
        if let Some(first) = self.history.first() {
            records[self.board.mode.index()] = first.records;
        }
        for r in records {
            writeln!(
                s,
                "{} {} {} {} {}",
                r.played,
                r.wins,
                r.best,
                r.fewest,
                r.peak_home.map_or("-".to_owned(), |v| v.to_string())
            )
            .unwrap()
        }
        for c in &self.deck {
            write!(s, "{c} ").unwrap()
        }
        write!(s, "{} ", self.history.len()).unwrap();
        for steps in self
            .history
            .iter()
            .map(|t| &t.steps)
            .chain(self.future.iter().rev())
        {
            write!(s, "{} ", steps.len()).unwrap();
            for a in steps {
                match a {
                    Action::Draw => s.push_str("D "),
                    Action::Move(Pick(p, i), d) => write!(s, "{p} {i} {d} ").unwrap(),
                }
            }
        }
        s
    }
    pub fn decode(s: &str) -> Option<Self> {
        let mut t = s.split_whitespace();
        let version = t.next()?;
        let legacy = match version {
            "S1" => true,
            "S2" | "S3" | "S4" | "S5" | "S6" => false,
            _ => {
                return None;
            }
        };
        let mode = t.next()?.parse::<u8>().ok()?;
        if mode > 3 {
            return None;
        }
        let mut g = Self::new(Mode {
            three: mode & 1 != 0,
            vegas: mode >= 2,
        });
        g.seconds = t.next()?.parse().ok()?;
        g.theme = match t.next()? {
            "0" => Theme::Emerald,
            "1" => Theme::Midnight,
            "2" => Theme::Charcoal,
            _ => return None,
        };
        g.muted = t.next()? == "1";
        if matches!(version, "S3" | "S4" | "S5" | "S6") {
            g.exclude_deal = t.next()? == "1"
        }
        if matches!(version, "S4" | "S5" | "S6") {
            g.vegas_carry = t.next()?.parse().ok()?;
        }
        if matches!(version, "S5" | "S6") {
            g.prior_streak = t.next()?.parse().ok()?;
        }
        let mut records = [Record::default(); 4];
        for r in &mut records {
            r.played = t.next()?.parse().ok()?;
            r.wins = t.next()?.parse().ok()?;
            r.best = t.next()?.parse().ok()?;
            r.fewest = t.next()?.parse().ok()?;
            // Older records prove a full score only when a win was recorded.
            r.peak_home = if version == "S6" {
                match t.next()? {
                    "-" => None,
                    n => Some(n.parse::<u8>().ok().filter(|&count| count <= 52)?),
                }
            } else {
                (r.wins > 0).then_some(52)
            };
        }
        let mut seen = [false; 52];
        for c in &mut g.deck {
            *c = t.next()?.parse().ok()?;
            if std::mem::replace(seen.get_mut(*c as usize)?, true) {
                return None;
            }
        }
        g.board = Board::deal(&g.deck, g.board.mode);
        let mut t = t.peekable();
        let cursor = if legacy {
            0
        } else {
            t.next()?.parse::<usize>().ok()?
        };
        let mut turns = vec![];
        let mut total = 0usize;
        while t.peek().is_some() {
            let len = if legacy { 1 } else { t.next()?.parse().ok()? };
            total = total.checked_add(len)?;
            if len == 0 || total > 20000 {
                return None;
            }
            let mut steps = Vec::new();
            for _ in 0..len {
                let p = t.next()?;
                steps.push(if p == "D" {
                    Action::Draw
                } else {
                    Action::Move(
                        Pick(p.parse().ok()?, t.next()?.parse().ok()?),
                        t.next()?.parse().ok()?,
                    )
                });
            }
            turns.push(steps)
        }
        if cursor > turns.len() {
            return None;
        }
        let old_records = records;
        if legacy && !turns.is_empty() {
            let r = &mut records[g.board.mode.index()];
            r.played = r.played.saturating_sub(1);
        }
        g.records = records;
        for steps in turns {
            if !g.perform(steps, Board::apply_recorded) {
                return None;
            }
        }
        if legacy {
            g.records = old_records;
            if g.board.won() {
                for turn in &mut g.history {
                    turn.records.wins = turn.records.wins.saturating_sub(1);
                }
            }
        } else {
            while g.history.len() > cursor {
                g.undo()
            }
        }
        Some(g)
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
    fn draw_one_has_three_passes_and_draw_three_recycles_in_both_scoring_modes() {
        for three in [true, false] {
            for vegas in [true, false] {
                let mut b = deal(three, vegas);
                for pass in 1..=100 {
                    for _ in 0..24 / b.mode.count() {
                        assert!(b.apply(Draw))
                    }
                    assert_eq!(pass, b.pass);
                    if !three && pass == 3 {
                        assert!(!b.apply(Draw));
                        break;
                    }
                    assert!(b.apply(Draw))
                }
            }
        }
    }
    #[test]
    fn draw_one_limit_survives_undo_redo_and_reopen() {
        let mut g = Game::new(Mode::default());
        for _ in 0..74 {
            assert!(g.play(Draw));
        }
        assert!(!g.play(Draw));
        g.undo();
        let mut g = Game::decode(&g.encode()).unwrap();
        assert_eq!(g.board.pass, 3);
        assert!(g.board.legal(Draw));
        g.redo();
        assert!(!g.play(Draw));
        // Restore a Classic game already on a fourth pass under the old rules.
        assert!(g.perform(vec![Draw], Board::apply_recorded));
        let mut resumed = Game::decode(&g.encode()).unwrap();
        assert_eq!(resumed.board, g.board);
        for _ in 0..24 {
            assert!(resumed.play(Draw));
        }
        assert!(!resumed.play(Draw));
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
        g.theme = Theme::Midnight;
        g.seconds = 91;
        for _ in 0..8 {
            assert!(g.play(Draw))
        }
        let before = g.encode();
        assert!(g.play(Draw));
        let mut restored = Game::decode(&g.encode()).unwrap();
        assert_eq!(restored.board, g.board);
        restored.undo();
        assert_eq!(restored.board, Game::decode(&before).unwrap().board);
        assert!(restored.can_redo());
        restored.redo();
        assert_eq!(restored.encode(), g.encode());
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
                let deal = g.board.clone();
                assert!(g.board.home_plan(true).is_empty());
                // Older saves can contain a single batch spanning stock draws.
                let mut trial = deal.clone();
                let mut plan = Vec::new();
                while !trial.won() {
                    let action = trial.home_move().unwrap_or(Draw);
                    assert!(trial.apply(action));
                    plan.push(action);
                }
                assert_eq!(g.board, deal);
                assert!(g.batch(plan.clone()));
                assert!(g.board.won());
                g.undo();
                assert_eq!(g.board, deal);
                let mut restored = Game::decode(&g.encode()).unwrap();
                restored.redo();
                assert!(restored.board.won());
                restored.undo();
                assert_eq!(restored.board, deal);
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
                assert_eq!(g.win_streak(), 1);
                assert_eq!(g.board.balance(), 208);
                assert_eq!(g.records[mode.index()].wins, 1);
                assert!(!g.play(Draw));
                g.undo();
                assert!(!g.board.won());
                g.redo();
                assert!(g.board.won());
                let r = Game::decode(&g.encode()).unwrap();
                assert_eq!(r.records, g.records);
                assert!(r.board.won());
                assert_eq!(r.win_streak(), 1);
                let mut replay = Game::decode(&r.encode()).unwrap();
                replay.replay();
                assert!(replay.batch(plan));
                assert_eq!(replay.win_streak(), 2);
                replay.undo();
                assert_eq!(replay.win_streak(), 1);
                replay.redo();
                replay.reset(mode);
                let mut replay = Game::decode(&replay.encode()).unwrap();
                assert_eq!(replay.win_streak(), 2);
                assert!(replay.play(Draw));
                assert_eq!(replay.win_streak(), 2);
                replay.replay();
                assert_eq!(replay.win_streak(), 0);
                let mut cleared = r;
                cleared.reset_stats();
                let mut cleared = Game::decode(&cleared.encode()).unwrap();
                cleared.undo();
                cleared.redo();
                assert_eq!(cleared.win_streak(), 0);
                assert_eq!(cleared.completed(), [Record::default(); 4]);
                g.reset(mode);
                assert_eq!(g.records[mode.index()].wins, 1);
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
                let Some(a) = b.available_hint() else { break };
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

#[cfg(test)]
mod controls {
    use super::*;
    fn empty() -> Board {
        Board {
            piles: Default::default(),
            fan_start: 0,
            hidden: [0; 7],
            pass: 1,
            mode: Mode::default(),
        }
    }
    #[test]
    fn send_home_chains_reveals_and_waste_but_never_draws() {
        let mut g = Game::new(Mode::default());
        g.board = empty();
        g.board.piles[0] = vec![1, 0];
        g.board.hidden[0] = 1;
        g.board.piles[WASTE] = vec![2];
        g.board.piles[STOCK] = vec![3];
        let before = g.board.clone();
        assert!(g.batch(g.board.home_plan(false)));
        assert_eq!(g.board.home(), 3);
        assert_eq!(g.board.piles[STOCK], [3]);
        assert_eq!(g.board.hidden[0], 0);
        g.undo();
        assert_eq!(g.board, before);
        g.redo();
        assert_eq!(g.board.home(), 3)
    }
    #[test]
    fn replay_preserves_the_deck_and_resets_progress() {
        let mut g = Game::new(Mode {
            three: true,
            vegas: true,
        });
        let first = g.board.clone();
        g.play(Action::Draw);
        g.play(Action::Draw);
        g.undo();
        assert!(g.can_redo());
        g.play(Action::Draw);
        assert!(!g.can_redo());
        g.seconds = 107;
        g.replay();
        assert_eq!(first, g.board);
        assert_eq!(g.moves(), 0);
        assert_eq!(g.seconds, 0);
        assert_eq!(g.board.balance(), -52)
    }
    #[test]
    fn vegas_balance_survives_mode_changes_replay_and_restore() {
        let one = Mode {
            three: false,
            vegas: true,
        };
        let mut g = Game::new(one);
        g.deck = (0..52).rev().collect();
        g.board = Board::deal(&g.deck, one);
        let save = g.encode();
        let v5 = save
            .replacen("S6", "S5", 1)
            .replace("0 0 0 0 -\n", "0 0 0 0\n");
        assert!(Game::decode(&v5).is_some());
        let v4 = v5.replacen("S5 2 0 2 0 0 0 0", "S4 2 0 2 0 0 0", 1);
        assert_eq!(Game::decode(&v4).unwrap().win_streak(), 0);
        let old = v4.replacen("S4 2 0 2 0 0 0", "S3 2 0 2 0 0", 1);
        assert_ne!(old, save);
        let mut g = Game::decode(&old).unwrap();
        assert!(g.play(Action::Move(Pick(0, 0), 7)));
        assert_eq!(g.vegas_balance(), -47);
        g.replay();
        assert_eq!(g.vegas_balance(), -99);
        assert!(g.play(Action::Move(Pick(0, 0), 7)));
        let mut g = Game::decode(&g.encode()).unwrap();
        assert_eq!(g.vegas_balance(), -94);
        g.undo();
        assert_eq!(g.vegas_balance(), -99);
        g.redo();
        g.reset(Mode::default());
        g.reset(Mode::default());
        let mut g = Game::decode(&g.encode()).unwrap();
        g.reset(Mode {
            three: true,
            vegas: true,
        });
        assert_eq!(g.vegas_balance(), -146);
        assert_eq!(Game::decode(&g.encode()).unwrap().vegas_balance(), -146);
    }
    #[test]
    fn hint_availability_tracks_undo_and_redo() {
        let mut g = Game::new(Mode::default());
        g.board = empty();
        g.board.piles[WASTE] = vec![0];
        assert!(g.board.available_hint().is_some());
        assert!(g.play(Action::Move(Pick(WASTE, 0), 7)));
        assert!(g.board.available_hint().is_none());
        g.undo();
        assert!(g.board.available_hint().is_some());
        g.redo();
        assert!(g.board.available_hint().is_none());
    }
    #[test]
    fn stock_loops_are_not_moves_and_hints_respect_last_pass() {
        let mut b = empty();
        b.piles[STOCK] = vec![3, 5, 8];
        assert_eq!(b.available_hint(), None);
        b.piles[WASTE] = vec![0, 4];
        assert_eq!(b.available_hint(), Some(Action::Draw));
        b.pass = 3;
        assert_eq!(b.available_hint(), None);
        b.piles[0] = vec![1];
        b.piles[8] = vec![13];
        assert_eq!(b.available_hint(), Some(Action::Move(Pick(8, 0), 0)));
    }
    #[test]
    fn equivalent_jacks_do_not_create_hints_or_hide_a_stall() {
        let mut b = empty();
        b.piles[0] = vec![23, 9]; // Jack of hearts, ten of spades
        b.piles[1] = vec![49]; // Jack of diamonds
        let swap = Action::Move(Pick(0, 1), 1);
        assert!(b.legal(swap));
        assert_eq!(b.available_hint(), None);
        b.piles[STOCK] = vec![26];
        assert_eq!(b.available_hint(), Some(Action::Draw));
        b.piles[STOCK].clear();
        b.piles[8] = (13..23).collect();
        assert_eq!(b.available_hint(), Some(swap));
        assert!(b.apply(swap));
        assert_eq!(b.available_hint(), Some(Action::Move(Pick(0, 0), 8)));
    }

    #[test]
    fn finish_requires_every_remaining_card_face_up_on_the_tableau() {
        let mut b = empty();
        for s in 0..4 {
            b.piles[7 + s] = (13 * s as u8..13 * s as u8 + 13).collect()
        }
        b.piles[7].truncate(11);
        b.piles[STOCK] = vec![12, 11];
        assert!(b.home_plan(true).is_empty());
        b.piles.swap(STOCK, WASTE);
        assert!(b.home_plan(true).is_empty());
        b.piles.swap(WASTE, 0);
        b.hidden[0] = 1;
        assert!(b.home_plan(true).is_empty());
        b.hidden[0] = 0;
        let plan = b.home_plan(true);
        assert_eq!(plan.len(), 2);
        for action in plan {
            assert!(b.apply(action));
        }
        assert!(b.won());
    }
    #[test]
    fn legacy_draw_is_undoable_after_migration() {
        let deck = (0..52).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
        let old = format!("S1 0 15 0 0 1 0 0 0 {} {deck} D", "0 ".repeat(12));
        let mut g = Game::decode(&old).unwrap();
        assert_eq!(g.records[0].played, 1);
        assert_eq!(g.moves(), 1);
        g.undo();
        assert_eq!(g.records[0].played, 0);
        g.redo();
        assert_eq!(g.records[0].played, 1);
    }
}

#[test]
fn reset_preserves_active_deal_and_clears_saved_history_stats() {
    let mut g = Game::new(Mode::default());
    g.records[0] = Record {
        played: 10,
        wins: 5,
        best: 60,
        fewest: 90,
        peak_home: Some(52),
    };
    g.records[3] = g.records[0];
    g.play(Action::Draw);
    g.play(Action::Draw);
    g.undo();
    assert_eq!(g.completed()[0].played, 10);
    let old = g.board.clone();
    g.reset_stats();
    let mut resumed = Game::decode(&g.encode()).unwrap();
    assert_eq!(resumed.board, old);
    assert_eq!(resumed.moves(), 1);
    resumed.redo();
    resumed.undo();
    assert_eq!(resumed.completed(), [Record::default(); 4]);
}

#[test]
fn table_choices_survive_replay_deals_and_reload() {
    let mut game = Game::new(Mode::default());
    for theme in [Theme::Emerald, Theme::Midnight, Theme::Charcoal] {
        game.theme = theme;
        game.replay();
        game.reset(Mode::default());
        let restored = Game::decode(&game.encode()).unwrap();
        assert_eq!(restored.theme, theme);
        assert_eq!(restored.board, game.board);
    }
}

#[test]
fn peak_score_survives_new_deals_and_reload_in_each_mode() {
    for i in 0..4 {
        let mode = Mode {
            three: i % 2 == 1,
            vegas: i >= 2,
        };
        let mut g = Game::new(mode);
        g.deck = (0..52).rev().collect();
        g.board = Board::deal(&g.deck, mode);
        assert!(g.play(Action::Move(Pick(0, 0), 7)));
        g.reset(mode);
        assert!(g.play(Action::Draw));
        g.replay();
        let mut restored = Game::decode(&g.encode()).unwrap();
        assert_eq!(restored.completed()[i].peak_home, Some(1));
        restored.reset_stats();
        assert_eq!(
            Game::decode(&restored.encode()).unwrap().records[i].peak_home,
            None
        );
    }
}
