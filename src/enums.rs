use aoc25::grid::Grid;
use std::{convert::Infallible, fmt::Display, str::FromStr};

use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Debug, Hash, Clone, Copy, Serialize, Deserialize)]
pub enum Tile {
    Block,
    Empty,
    Letter(char),
    // Rebus(String)
}

#[derive(PartialEq, Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub enum Direction {
    #[default]
    Across,
    Down,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(1) = f.width() {
            match self {
                Direction::Across => write!(f, "A"),
                Direction::Down => write!(f, "D"),
            }
        } else {
            match self {
                Direction::Across => write!(f, "Across"),
                Direction::Down => write!(f, "Down"),
            }
        }
    }
}

impl Direction {
    pub fn step(&self) -> (isize, isize) {
        match self {
            Direction::Across => (1, 0),
            Direction::Down => (0, 1),
        }
    }

    pub fn step_back(&self) -> (isize, isize) {
        match self {
            Direction::Across => (-1, 0),
            Direction::Down => (0, -1),
        }
    }

    pub fn invert(&self) -> Self {
        match self {
            Direction::Across => Direction::Down,
            Direction::Down => Direction::Across,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)]
pub enum Mode {
    #[default]
    Solve,
    Construct,
    // Correct
}

impl Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mode = match self {
            Mode::Solve => "Solve",
            Mode::Construct => "Construct",
        };
        write!(f, "{mode}",)
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Symmetry {
    None,
    Radial,
    Horizontal,
    Vertical,
    MajorDiag,
    MinorDiag,
}

impl FromStr for Symmetry {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "radial" => Ok(Self::Radial),
            "horiz" => Ok(Self::Horizontal),
            "vert" => Ok(Self::Vertical),
            "major" => Ok(Self::MajorDiag),
            "minor" => Ok(Self::MinorDiag),
            _ => Ok(Self::None),
        }
    }
}

impl Symmetry {
    pub fn set(&self, grid: &mut Grid<Tile>, (x, y): (usize, usize), tile: Tile) {
        let w = grid.width() - 1;
        let h = grid.height() - 1;

        let mut operation = |x, y| {
            grid.set(x, y, tile);
        };

        operation(x, y);
        match self {
            Self::Radial => operation(w - x, h - y),
            Self::Horizontal => operation(w - x, y),
            Self::Vertical => operation(x, h - y),
            Self::MajorDiag => operation(y, x),
            Self::MinorDiag => operation(h - y, w - x),
            _ => {}
        };
    }

    pub fn value(&self) -> &'static str {
        match self {
            Symmetry::None => "",
            Symmetry::Radial => "radial",
            Symmetry::Horizontal => "horiz",
            Symmetry::Vertical => "vert",
            Symmetry::MajorDiag => "major",
            Symmetry::MinorDiag => "minor",
        }
    }
}

pub enum Candidate {
    Count(usize),
    Filled,
}

impl Display for Candidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Candidate::Count(x) => write!(f, "{x}"),
            Candidate::Filled => write!(f, "__"),
        }
    }
}

impl Candidate {
    pub fn possible(&self) -> bool {
        !matches!(self, Self::Count(0))
    }
}
