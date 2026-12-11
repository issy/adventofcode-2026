use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Up, Self::Down, Self::Left, Self::Right].into_iter()
    }

    fn rotate(&self) -> Self {
        match self {
            Direction::Up => Self::Right,
            Direction::Down => Self::Left,
            Direction::Left => Self::Up,
            Direction::Right => Self::Down,
        }
    }

    pub fn opposite(&self) -> Self {
        match self {
            Direction::Up => Self::Down,
            Direction::Down => Self::Up,
            Direction::Left => Self::Right,
            Direction::Right => Self::Left,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct CoordinateOffset(pub (Direction, usize), pub (Direction, usize));

impl CoordinateOffset {
    pub fn new(x: isize, y: isize) -> Self {
        CoordinateOffset(
            (
                if x.is_negative() {
                    Direction::Left
                } else {
                    Direction::Right
                },
                x.abs() as usize,
            ),
            (
                if y.is_negative() {
                    Direction::Down
                } else {
                    Direction::Up
                },
                y.abs() as usize,
            ),
        )
    }

    pub fn rotate(&self) -> Self {
        let (a_direction, a) = self.0;
        let (b_direction, b) = self.1;

        CoordinateOffset((a_direction.rotate(), a), (b_direction.rotate(), b))
    }

    pub fn is_in_direction(&self, direction: &Direction) -> bool {
        self.0.0.eq(direction) || self.1.0.eq(direction)
    }

    pub fn invert(&self) -> Self {
        Self(
            (self.0.0.opposite(), self.0.1),
            (self.1.0.opposite(), self.1.1),
        )
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Coordinate {
    pub x: usize,
    pub y: usize,
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(format!("Coordinate({}, {})", self.x, self.y).as_str())
    }
}

impl Coordinate {
    pub fn new(x: usize, y: usize) -> Self {
        Coordinate { x, y }
    }

    pub fn distance(&self, other: &Self) -> CoordinateOffset {
        let distance_x = (self.x as isize) - (other.x as isize);
        let offset_x = if distance_x.is_negative() {
            (Direction::Left, distance_x.abs() as usize)
        } else {
            (Direction::Right, distance_x as usize)
        };

        let distance_y = (self.y as isize) - (other.y as isize);
        let offset_y = if distance_y.is_negative() {
            (Direction::Down, distance_y.abs() as usize)
        } else {
            (Direction::Up, distance_y as usize)
        };

        CoordinateOffset(offset_x, offset_y)
    }

    pub fn direction_to(&self, other: &Self) -> HashSet<Direction> {
        let mut directions = HashSet::with_capacity(2);
        if self.x != other.x {
            directions.insert(if self.x > other.x {
                Direction::Left
            } else {
                Direction::Right
            });
        }
        if self.y != other.y {
            directions.insert(if self.y > other.y {
                Direction::Down
            } else {
                Direction::Up
            });
        }
        directions
    }

    pub fn apply_offset(&self, offset: &CoordinateOffset) -> Option<Self> {
        self.offset(&offset.0.0, &offset.0.1)
            .and_then(|c| c.offset(&offset.1.0, &offset.1.1))
    }

    pub fn offset(&self, direction: &Direction, amount: &usize) -> Option<Self> {
        match direction {
            Direction::Up => Some(Self::new(self.x, self.y + amount)),
            Direction::Down => self.y.checked_sub(*amount).map(|y| Self::new(self.x, y)),
            Direction::Left => self.x.checked_sub(*amount).map(|x| Self::new(x, self.y)),
            Direction::Right => Some(Self::new(self.x + amount, self.y)),
        }
    }
}

pub struct GridOverrideWrapper<'a, T: Copy> {
    grid: &'a Grid<T>,
    overrides: HashMap<Coordinate, T>,
}

impl<'a, T: Copy> GridOverrideWrapper<'a, T> {
    pub fn new(grid: &'a Grid<T>) -> Self {
        Self {
            grid,
            overrides: HashMap::new(),
        }
    }

    pub fn insert(&mut self, coordinate: Coordinate, value: T) {
        self.overrides.insert(coordinate, value);
    }

    pub fn get(&self, coordinate: &Coordinate) -> Option<T> {
        self.overrides
            .get(coordinate)
            .copied()
            .or(self.grid.item_at(coordinate))
    }

    pub fn to_new_grid(&self) -> Grid<T> {
        self.grid.apply_overrides(&self.overrides)
    }
}

#[derive(Debug, Clone)]
pub struct Grid<T: Copy> {
    rows: Vec<Vec<T>>,
    pub max_x: usize,
    pub max_y: usize,
}

impl<T: Copy> Grid<T> {
    pub fn new(rows: Vec<Vec<T>>) -> Self {
        let max_x = rows.first().unwrap().len() - 1;
        let max_y = rows.len() - 1;
        Self { rows, max_x, max_y }
    }

    pub fn item_at(&self, coordinate: &Coordinate) -> Option<T> {
        self.rows
            .get(coordinate.y)
            .and_then(|row| row.get(coordinate.x))
            .copied()
    }

    /// Top-to-bottom, left-to-right
    pub fn coordinates(&self) -> impl Iterator<Item = Coordinate> {
        (0..=self.max_y).rev().flat_map(|y| {
            (0..=self.max_x)
                .map(|x| Coordinate::new(x, y))
                .collect::<Vec<_>>()
        })
    }

    pub fn items(&self) -> impl Iterator<Item = (T, Coordinate)> {
        self.coordinates().map(|c| (self.item_at(&c).unwrap(), c))
    }

    fn apply_overrides(&self, overrides: &HashMap<Coordinate, T>) -> Self {
        let mut rows = self.rows.clone();
        overrides.into_iter().for_each(|(c, t)| {
            rows[c.y][c.x] = *t;
        });
        Self::new(rows)
    }
}

impl<T: Copy> Display for Grid<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let full = self
            .rows
            .iter()
            .rev()
            .map(|row| {
                row.iter()
                    .map(|t| format!("{}", t))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .collect::<Vec<_>>()
            .join("\n");
        write!(f, "{}", full)
    }
}
