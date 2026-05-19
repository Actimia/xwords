use std::{
    collections::{BTreeMap, HashMap, HashSet},
    iter::once,
};

use aoc25::grid::Grid;

#[derive(PartialEq, Eq, Debug, Hash, Clone, Copy)]
pub enum Tile {
    Block,
    Empty,
    Letter(char),
    // Rebus(String)
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Direction {
    Across,
    Down,
}

impl Direction {
    fn step(&self) -> (isize, isize) {
        match self {
            Direction::Across => (1, 0),
            Direction::Down => (0, 1),
        }
    }

    fn step_back(&self) -> (isize, isize) {
        match self {
            Direction::Across => (-1, 0),
            Direction::Down => (0, -1),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Crossword {
    pub grid: Grid<Tile>,

    pub across_clues: BTreeMap<usize, String>,
    pub down_clues: BTreeMap<usize, String>,

    across_clue_cells: HashMap<(usize, usize), usize>,
    down_clue_cells: HashMap<(usize, usize), usize>,

    x: usize,
    y: usize,
    direction: Direction,
}

impl Crossword {
    pub fn new(w: usize, h: usize) -> Self {
        assert!(w > 0);
        assert!(h > 0);
        let grid = Grid::new(w, h, Tile::Empty);
        Self {
            grid,
            x: 0,
            y: 0,
            direction: Direction::Across,
            across_clues: Default::default(),
            down_clues: Default::default(),
            across_clue_cells: Default::default(),
            down_clue_cells: Default::default(),
        }
    }

    pub fn set_cursor(&mut self, x: usize, y: usize) {
        assert!(self.grid.get(x, y).is_some());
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
        self.grid.get(self.x, self.y).copied()
    }

    pub fn toggle_block(&mut self) {
        match self.get_tile() {
            None => {} // oob, ignore
            Some(Tile::Block) => {
                self.grid.set(self.x, self.y, Tile::Empty);
            }
            Some(_) => {
                self.grid.set(self.x, self.y, Tile::Block);
            }
        }
        self.advance_cursor();
        self.update_clue_cells();
    }

    pub fn move_cursor(&mut self, (xdelta, ydelta): (isize, isize)) {
        let target_x = self.x.saturating_add_signed(xdelta);
        let target_y = self.y.saturating_add_signed(ydelta);

        if self.grid.get(target_x, target_y).is_some() {
            self.x = target_x;
            self.y = target_y;
        }
    }

    pub fn advance_cursor(&mut self) {
        self.move_cursor(self.direction.step());
    }

    pub fn advance_cursor_back(&mut self) {
        self.move_cursor(self.direction.step_back());
    }

    pub fn word_cells(&self) -> HashSet<(usize, usize)> {
        let mut res = HashSet::new();
        if let Some(Tile::Block) | None = self.get_tile() {
            return res;
        }
        res.insert((self.x, self.y));
        res.extend(
            self.grid
                .step((self.x, self.y), self.direction.step())
                .take_while(|(c, _)| !matches!(c, Tile::Block))
                .map(|(_, coords)| coords),
        );
        res.extend(
            self.grid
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
        let word_cells = self.word_cells();

        let clue_cells = match self.direction {
            Direction::Across => &self.across_clue_cells,
            Direction::Down => &self.down_clue_cells,
        };

        let word = word_cells
            .iter()
            .map(|coords| clue_cells.get(coords))
            .flatten()
            .next();

        word.map(|num| (*num, self.direction))
    }

    pub fn set_letter(&mut self, letter: char) {
        if let Some(Tile::Block) | None = self.get_tile() {
            return;
        }
        if let Some(letter) = letter.to_uppercase().next() {
            self.grid.set(self.x, self.y, Tile::Letter(letter));
            self.advance_cursor();
        }
    }

    pub fn clear_letter(&mut self) {
        match self.get_tile() {
            None | Some(Tile::Block) => return,
            Some(Tile::Empty) => self.advance_cursor_back(),
            _ => {}
        }
        self.grid.set(self.x, self.y, Tile::Empty);
    }

    pub fn toggle_direction(&mut self) {
        self.direction = match self.direction {
            Direction::Across => Direction::Down,
            Direction::Down => Direction::Across,
        }
    }

    pub fn across_clue_cell(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        match self.grid.get(x, y) {
            Some(Tile::Block) => return None,
            None => return None,
            _ => (),
        }
        for (tile, (w, h)) in self.grid.step((x, y), (-1, 0)) {
            match *tile {
                Tile::Block => return Some((w + 1, h)),
                Tile::Empty => continue,
                Tile::Letter(_) => continue,
            }
        }

        // we reached the end of the grid without hitting a Block, so the clue cell must be at the edge
        Some((0, y))
    }

    fn update_clue_cells(&mut self) {
        let mut new_across_clue_cells = HashMap::default();
        let mut new_down_clue_cells = HashMap::default();
        let mut clue_index: usize = 1;

        // we need to manually iterate due to row-wise storage
        for y in 0..self.grid.rows() {
            for x in 0..self.grid.cols() {
                if let Some(Tile::Block) | None = self.grid.get(x, y) {
                    continue;
                }

                let mut added = false;
                // TODO: check for minimum word length
                // cell to the left is blocked => is across clue cell
                if let Some(Tile::Block) | None = self.grid.get(x.wrapping_sub(1), y) {
                    new_across_clue_cells.insert((x, y), clue_index);
                    added = true;
                }
                // cell above is blocked => is down clue cell
                if let Some(Tile::Block) | None = self.grid.get(x, y.wrapping_sub(1)) {
                    new_down_clue_cells.insert((x, y), clue_index);
                    added = true;
                }
                if added {
                    clue_index += 1;
                }
            }
        }

        fn reconcile_clues(
            cells: &HashMap<(usize, usize), usize>,
            old_cells: &HashMap<(usize, usize), usize>,
            old_clues: &BTreeMap<usize, String>,
        ) -> BTreeMap<usize, String> {
            let mut new_clues: BTreeMap<usize, String> =
                cells.values().map(|num| (*num, "".to_owned())).collect();

            // clues that did not change can stay
            for (num, idx) in cells {
                if let Some(old_idx) = old_cells.get(num) {
                    if old_idx == idx {
                        if let Some(clue) = old_clues.get(idx) {
                            new_clues.insert(*idx, clue.clone());
                        }
                    }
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

    pub fn get_clue_number(&self, x: usize, y: usize) -> Option<usize> {
        self.across_clue_cells
            .get(&(x, y))
            .or_else(|| self.down_clue_cells.get(&(x, y)))
            .copied()
    }

    /// Get the current clue cells for the active direction
    fn clue_cells(&self) -> &HashMap<(usize, usize), usize> {
        match self.direction {
            Direction::Across => &self.across_clue_cells,
            Direction::Down => &self.down_clue_cells,
        }
    }

    /// Get the current clues for the active direction
    fn clues(&self) -> &BTreeMap<usize, String> {
        match self.direction {
            Direction::Across => &self.across_clues,
            Direction::Down => &self.down_clues,
        }
    }

    pub fn current_clue(&self) -> Option<(usize, Direction, String)> {
        if let Some(Tile::Block) | None = self.get_tile() {
            return None;
        }

        let clue_cells = self.clue_cells();
        let clues = self.clues();

        let cells = once((&Tile::Empty, (self.x, self.y)))
            .chain(self.grid.step((self.x, self.y), self.direction.step_back()));

        for (_, coords) in cells {
            if let Some(clue_num) = clue_cells.get(&coords) {
                return clues
                    .get(clue_num)
                    .map(|clue| (*clue_num, self.direction, clue.clone()));
            }
        }

        None
    }

    pub fn go_to_next_word(&mut self) -> Option<()> {
        let (cur, _, _) = self.current_clue()?;
        // TODO: proper reverse lookup
        let ((x, y), _) = self
            .clue_cells()
            .iter()
            .filter(|(_, num)| **num > cur)
            .min_by_key(|(_, num)| **num)?;
        self.set_cursor(*x, *y);
        Some(())
    }

    pub fn go_to_previous_word(&mut self) -> Option<()> {
        let (cur, _, _) = self.current_clue()?;
        // TODO: proper reverse lookup
        let ((x, y), _) = self
            .clue_cells()
            .iter()
            .filter(|(_, num)| **num < cur)
            .max_by_key(|(_, num)| **num)?;
        self.set_cursor(*x, *y);
        Some(())
    }
}
