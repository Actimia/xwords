use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

use anyhow::{Result, anyhow, bail, ensure};
use aoc25::{exts::duration::DurationExt, grid::Grid};
use bimap::BiHashMap;
use serde::{Deserialize, Serialize};

use crate::enums::Candidate;
pub use crate::{dictionary::Dictionary, enums::Symmetry, position::Position};
mod position;

mod enums;
pub use enums::{Direction, Mode, Tile};

pub mod dictionary;
use itertools::Itertools;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crossword {
    pub title: String,
    grid: Grid<Tile>,

    across_clues: BTreeMap<usize, String>,
    down_clues: BTreeMap<usize, String>,

    across_clue_cells: BiHashMap<Position, usize>,
    down_clue_cells: BiHashMap<Position, usize>,
}

impl Crossword {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0);
        assert!(height > 0);
        let grid = Grid::new(width, height, Tile::Empty);
        let mut res = Self {
            title: "New Crossword".to_owned(),
            grid,
            across_clues: Default::default(),
            down_clues: Default::default(),
            across_clue_cells: Default::default(),
            down_clue_cells: Default::default(),
        };
        res.update_clue_cells();
        res
    }

    pub fn width(&self) -> usize {
        self.grid.width()
    }

    pub fn height(&self) -> usize {
        self.grid.height()
    }

    pub fn get_clue(&self, dir: Direction, num: usize) -> Option<&str> {
        self.clues(dir).get(&num).map(String::as_ref)
    }

    pub fn clues(&self, dir: Direction) -> &BTreeMap<usize, String> {
        match dir {
            Direction::Across => &self.across_clues,
            Direction::Down => &self.down_clues,
        }
    }

    pub fn clue_cells(&self, dir: Direction) -> &BiHashMap<Position, usize> {
        match dir {
            Direction::Across => &self.across_clue_cells,
            Direction::Down => &self.down_clue_cells,
        }
    }

    pub fn set_clue(&mut self, dir: Direction, num: usize, clue: impl Into<String>) {
        let clues = match dir {
            Direction::Across => &mut self.across_clues,
            Direction::Down => &mut self.down_clues,
        };

        clues.insert(num, clue.into());
    }

    pub fn get_clue_number(&self, x: usize, y: usize) -> Option<usize> {
        self.across_clue_cells
            .get_by_left(&(x, y).into())
            .or_else(|| self.down_clue_cells.get_by_left(&(x, y).into()))
            .copied()
    }

    fn update_clue_cells(&mut self) {
        let mut new_across_clue_cells = BiHashMap::default();
        let mut new_down_clue_cells = BiHashMap::default();
        let mut clue_index: usize = 1;

        // we need to manually iterate due to row-wise storage
        for y in 0..self.grid.height() {
            for x in 0..self.grid.width() {
                if let Some(Tile::Block) | None = self.grid.get(x, y) {
                    continue;
                }

                let mut added = false;
                // TODO: check for minimum word length
                // cell to the left is blocked => is across clue cell
                if let Some(Tile::Block) | None = self.grid.get(x.wrapping_sub(1), y) {
                    new_across_clue_cells.insert((x, y).into(), clue_index);
                    added = true;
                }
                // cell above is blocked => is down clue cell
                if let Some(Tile::Block) | None = self.grid.get(x, y.wrapping_sub(1)) {
                    new_down_clue_cells.insert((x, y).into(), clue_index);
                    added = true;
                }
                if added {
                    clue_index += 1;
                }
            }
        }

        fn reconcile_clues(
            cells: &BiHashMap<Position, usize>,
            old_cells: &BiHashMap<Position, usize>,
            old_clues: &BTreeMap<usize, String>,
        ) -> BTreeMap<usize, String> {
            let mut new_clues: BTreeMap<usize, String> = cells
                .right_values()
                .map(|&num| (num, "".to_owned()))
                .collect();

            // clues that did not change can stay
            for (num, idx) in cells {
                if let Some(old_idx) = old_cells.get_by_left(num)
                    && old_idx == idx
                    && let Some(clue) = old_clues.get(idx)
                {
                    new_clues.insert(*idx, clue.clone());
                }
            }

            new_clues
        }

        self.across_clues = reconcile_clues(
            &new_across_clue_cells,
            &self.across_clue_cells,
            &self.across_clues,
        );
        self.across_clue_cells = new_across_clue_cells;

        self.down_clues = reconcile_clues(
            &new_down_clue_cells,
            &self.down_clue_cells,
            &self.down_clues,
        );
        self.down_clue_cells = new_down_clue_cells;
    }

    pub fn build_regex(&self, dir: Direction, x: usize, y: usize) -> Result<(String, usize)> {
        let (_, (cx, cy)) = self
            .grid
            .step((x, y), dir.step_back())
            .take_while(|(t, _)| !matches!(t, Tile::Block))
            .last()
            .ok_or(anyhow!("Could not find start"))?;

        let index = x.abs_diff(cx).max(y.abs_diff(cy));

        let cells = self
            .grid
            .step((cx, cy), dir.step())
            .take_while(|(t, _)| !matches!(t, Tile::Block));

        let regex: String = cells
            .map(|(t, _)| match t {
                Tile::Empty => '.',
                Tile::Letter(letter) => letter.to_ascii_lowercase(),
                Tile::Block => unreachable!(),
            })
            .collect();

        Ok((regex, index))
    }
}

pub struct Game {
    pub xword: Crossword,
    mode: Mode,
    input: Grid<Tile>,
    x: usize,
    y: usize,
    direction: Direction,
    pub symmetry: Symmetry,
}

impl Game {
    pub fn new(xword: Crossword) -> Self {
        let input = Grid::from_data(
            xword.grid.cells().map(|(_, _, c)| match c {
                Tile::Block => Tile::Block,
                _ => Tile::Empty,
            }),
            xword.grid.width(),
        )
        .expect("from existing grid");

        let mut res = Self {
            xword,
            input,
            mode: Mode::Solve,
            x: 0,
            y: 0,
            direction: Direction::Across,
            symmetry: Symmetry::None,
        };
        res.move_to_word(res.direction, 1);
        res
    }

    pub fn grid(&self) -> &Grid<Tile> {
        match self.mode {
            Mode::Solve => &self.input,
            Mode::Construct => &self.xword.grid,
        }
    }

    pub fn cells(&self) -> impl Iterator<Item = (usize, usize, &Tile)> {
        self.grid().cells()
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode
    }

    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            Mode::Solve => Mode::Construct,
            Mode::Construct => Mode::Solve,
        }
    }

    pub fn construct(&self) -> bool {
        matches!(self.mode, Mode::Construct)
    }

    pub fn solve(&self) -> bool {
        matches!(self.mode, Mode::Solve)
    }

    pub fn is_solved(&self) -> bool {
        self.solve() && self.xword.grid == self.input
    }

    pub fn set_cursor(&mut self, x: usize, y: usize) {
        if self.grid().get(x, y).is_none() {
            return;
        }
        self.x = x;
        self.y = y;
    }

    pub fn set_cursor_click(&mut self, x: usize, y: usize) {
        if self.x == x && self.y == y {
            self.toggle_direction();
        } else {
            self.set_cursor(x, y);
        }
    }

    fn get_tile(&self) -> Option<Tile> {
        self.grid().get(self.x, self.y).copied()
    }

    pub fn toggle_block(&mut self) {
        if !self.construct() {
            return;
        }
        match self.get_tile() {
            None => {} // oob, ignore
            Some(Tile::Block) => {
                self.symmetry
                    .set(&mut self.input, (self.x, self.y), Tile::Empty);
                self.symmetry
                    .set(&mut self.xword.grid, (self.x, self.y), Tile::Empty);
            }
            Some(_) => {
                self.symmetry
                    .set(&mut self.input, (self.x, self.y), Tile::Block);
                self.symmetry
                    .set(&mut self.xword.grid, (self.x, self.y), Tile::Block);
            }
        }
        self.advance_cursor();
        self.xword.update_clue_cells();
    }

    pub fn move_cursor(&mut self, (xdelta, ydelta): (isize, isize)) {
        let target_x = self.x.saturating_add_signed(xdelta);
        let target_y = self.y.saturating_add_signed(ydelta);

        if self.grid().get(target_x, target_y).is_some() {
            self.x = target_x;
            self.y = target_y;
        }
    }

    pub fn advance_cursor(&mut self) {
        let xy = self
            .grid()
            .step((self.x, self.y), self.direction.step())
            .skip(1)
            .take_while(|(t, _)| !matches!(t, Tile::Block))
            .find_map(|(t, xy)| match t {
                Tile::Empty => Some(xy),
                Tile::Letter(_) => Some(xy),
                _ => None,
            });

        if let Some((x, y)) = xy {
            self.x = x;
            self.y = y;
        }
    }

    pub fn word_cells(&self) -> HashSet<(usize, usize)> {
        let mut res = HashSet::new();
        if let Some(Tile::Block) | None = self.get_tile() {
            return res;
        }
        res.extend(
            self.grid()
                .step((self.x, self.y), self.direction.step())
                .take_while(|(c, _)| !matches!(c, Tile::Block))
                .map(|(_, coords)| coords),
        );
        res.extend(
            self.grid()
                .step((self.x, self.y), self.direction.step_back())
                .take_while(|(c, _)| !matches!(c, Tile::Block))
                .map(|(_, coords)| coords),
        );
        res
    }

    pub fn cursor(&self) -> (usize, usize) {
        (self.x, self.y)
    }

    pub fn active_word(&self) -> Option<(usize, Direction)> {
        let clue_cells = self.clue_cells();
        self.word_cells()
            .iter()
            .find_map(|coords| clue_cells.get_by_left(&coords.into()))
            .map(|&num| (num, self.direction))
    }

    pub fn solved_clues(&self, dir: Direction) -> HashSet<usize> {
        let mut res = HashSet::default();
        if self.construct() {
            return res;
        }

        for (&Position(x, y), &idx) in self.xword.clue_cells(dir) {
            let solved = self
                .input
                .step((x, y), dir.step())
                .take_while(|(tile, _)| !matches!(tile, Tile::Block))
                .all(|(tile, _)| matches!(tile, Tile::Letter(_)));
            if solved {
                res.insert(idx);
            }
        }
        res
    }

    pub fn set_letter(&mut self, letter: char) {
        if let Some(Tile::Block) | None = self.get_tile() {
            return;
        }
        let grid = match self.mode {
            Mode::Solve => &mut self.input,
            Mode::Construct => &mut self.xword.grid,
        };
        if let Some(letter) = letter.to_uppercase().next() {
            grid.set(self.x, self.y, Tile::Letter(letter));
            self.advance_cursor();
        }
    }

    pub fn peek_tile(&self, step: (isize, isize)) -> Option<&Tile> {
        self.grid().get(
            self.x.wrapping_add_signed(step.0),
            self.y.wrapping_add_signed(step.1),
        )
    }

    pub fn clear_letter(&mut self) {
        if let Some(Tile::Empty) = self.get_tile() {
            if let Some(Tile::Block) = self.peek_tile(self.direction.step_back()) {
                return;
            }
            self.move_cursor(self.direction.step_back());
        }
        if let Some(Tile::Block) | None = self.get_tile() {
            return;
        }
        let grid = match self.mode {
            Mode::Solve => &mut self.input,
            Mode::Construct => &mut self.xword.grid,
        };
        grid.set(self.x, self.y, Tile::Empty);
    }

    pub fn toggle_direction(&mut self) {
        self.direction = self.direction.invert();
    }

    /// Get the current clue cells for the active direction
    fn clue_cells(&self) -> &BiHashMap<Position, usize> {
        match self.direction {
            Direction::Across => &self.xword.across_clue_cells,
            Direction::Down => &self.xword.down_clue_cells,
        }
    }

    /// Get the current clues for the active direction
    fn clues(&self) -> &BTreeMap<usize, String> {
        match self.direction {
            Direction::Across => &self.xword.across_clues,
            Direction::Down => &self.xword.down_clues,
        }
    }

    pub fn current_clue(&self) -> Option<(usize, Direction, String)> {
        if let Some(Tile::Block) | None = self.get_tile() {
            return None;
        }

        let clue_cells = self.clue_cells();
        let clues = self.clues();

        let cells = self
            .grid()
            .step((self.x, self.y), self.direction.step_back());

        for (_, coords) in cells {
            if let Some(clue_num) = clue_cells.get_by_left(&coords.into()) {
                return clues
                    .get(clue_num)
                    .map(|clue| (*clue_num, self.direction, clue.clone()));
            }
        }

        None
    }

    pub fn move_to_word(&mut self, direction: Direction, index: usize) -> Option<()> {
        if let Some((idx, dir, _)) = self.current_clue()
            && index == idx
            && direction == dir
        {
            // don't move if we are already in that word
            return None;
        }

        let clue_cells = match direction {
            Direction::Across => &self.xword.across_clue_cells,
            Direction::Down => &self.xword.down_clue_cells,
        };

        let (&Position(x, y), _) = clue_cells.iter().find(|&(_, &i)| i == index)?;
        self.set_cursor(x, y);
        self.direction = direction;

        Some(())
    }

    pub fn go_to_next_word(&mut self) -> Option<()> {
        let (cur, _, _) = self.current_clue()?;
        let (&max_clue_num, _) = self.clues().last_key_value()?;

        let next_clue_cell =
            ((cur + 1)..=max_clue_num).find_map(|num| self.clue_cells().get_by_right(&num));

        let Position(x, y) = next_clue_cell.copied().or_else(|| {
            self.direction = self.direction.invert();
            let (first, _) = self.clues().first_key_value()?;
            self.clue_cells().get_by_right(first).copied()
        })?;

        self.set_cursor(x, y);
        if !matches!(self.get_tile(), Some(Tile::Empty)) {
            self.advance_cursor();
        }
        Some(())
    }

    pub fn go_to_previous_word(&mut self) -> Option<()> {
        let (cur_clue, _, _) = self.current_clue()?;

        let prev_clue_cell = (1..cur_clue)
            .rev()
            .find_map(|num| self.clue_cells().get_by_right(&num));

        let Position(x, y) = prev_clue_cell.copied().or_else(|| {
            self.direction = self.direction.invert();
            let (last, _) = self.clues().last_key_value()?;
            self.clue_cells().get_by_right(last).copied()
        })?;

        self.set_cursor(x, y);
        if !matches!(self.get_tile(), Some(Tile::Empty)) {
            self.advance_cursor();
        }
        Some(())
    }

    pub fn print_suggestions(&self, dictionary: Arc<Dictionary>) -> Result<()> {
        ensure!(self.construct(), "Must be in construction mode");

        if let None | Some(Tile::Block) = self.get_tile() {
            bail!("Not a word cell");
        }

        let (regex, _) = self.xword.build_regex(self.direction, self.x, self.y)?;

        let start = Instant::now();
        let possible = dictionary.lookup_with_freq(&regex)?;
        println!(
            "There are {} possible entries for '{regex}':",
            possible.len()
        );

        let mut cross_cache: HashMap<String, usize> = HashMap::new();
        let start_cell = self.word_cells().iter().min().copied().unwrap();
        let step = self.direction.step();

        let mut compute_crosses = |word: &str, index: usize, ch: char| {
            if ch == '.' {
                let (cross_x, cross_y) = (
                    start_cell.0.wrapping_add_signed(index as isize * step.0),
                    start_cell.1.wrapping_add_signed(index as isize * step.1),
                );
                let (mut cross_regex, cross_index) = self
                    .xword
                    .build_regex(self.direction.invert(), cross_x, cross_y)
                    .unwrap();

                let inserted = &word[index..(index + 1)];
                cross_regex.replace_range(cross_index..(cross_index + 1), inserted);

                let cross_words = cross_cache
                    .entry(cross_regex)
                    .or_insert_with_key(|regex| dictionary.lookup_with_freq(regex).unwrap().len());
                Candidate::Count(*cross_words)
            } else {
                Candidate::Filled
            }
        };

        possible
            .iter()
            .rev()
            .flat_map(|(word, _)| {
                let crosses: Vec<_> = regex
                    .chars()
                    .enumerate()
                    .map(|(index, ch)| compute_crosses(word, index, ch))
                    .collect();

                if crosses.iter().all(|c| c.possible()) {
                    Some((word, crosses))
                } else {
                    None
                }
            })
            .take(25)
            .for_each(|(word, crosses)| {
                let xs = crosses.iter().map(|x| format!("{x}")).join(", ");
                println!("  {word} [{xs}]");
            });

        println!("Lookup took {}", start.elapsed().display());

        Ok(())
    }

    pub fn save_game(&self) {
        let game = serde_json::to_string(&self.xword).unwrap();
        println!("{game}")
    }
}

pub struct CrosswordStats {
    pub word_lengths: BTreeMap<usize, usize>,
    pub num_blocks: usize,
    pub num_cells: usize,
}

impl CrosswordStats {
    fn compute_word_lengths(xw: &Crossword) -> BTreeMap<usize, usize> {
        let mut lengths = BTreeMap::new();
        let find_len = |x: usize, y: usize, dir: Direction| {
            xw.grid
                .step((x, y), dir.step())
                .take_while(|(t, _)| !matches!(t, Tile::Block))
                .count()
        };
        for (&Position(x, y), _) in &xw.across_clue_cells {
            let len = find_len(x, y, Direction::Across);
            *lengths.entry(len).or_default() += 1;
        }
        for (&Position(x, y), _) in &xw.down_clue_cells {
            let len = find_len(x, y, Direction::Down);
            *lengths.entry(len).or_default() += 1;
        }
        lengths
    }

    fn compute_num_blocks(xw: &Crossword) -> usize {
        xw.grid
            .cells()
            .filter(|(_, _, t)| matches!(t, Tile::Block))
            .count()
    }

    pub fn compute(xw: &Crossword) -> Self {
        Self {
            word_lengths: CrosswordStats::compute_word_lengths(xw),
            num_blocks: CrosswordStats::compute_num_blocks(xw),
            num_cells: xw.height() * xw.width(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::assert_matches;

    const DEFAULT_GAME: &str = include_str!("../xwords/mini1.json");

    #[test]
    fn test_game() {
        let mut xw = Game::new(serde_json::from_str(DEFAULT_GAME).unwrap());
        xw.set_cursor(2, 2);
        assert_matches!(xw.current_clue(), Some((5, Direction::Across, _)));
        xw.toggle_direction();
        assert_matches!(xw.current_clue(), Some((1, Direction::Down, _)));
    }
}
