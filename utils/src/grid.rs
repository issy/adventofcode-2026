use std::fmt::{Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn rotate(&self) -> Self {
        match self {
            Direction::Up => Self::Right,
            Direction::Down => Self::Left,
            Direction::Left => Self::Up,
            Direction::Right => Self::Down,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct CoordinateOffset(pub (Direction, usize), pub (Direction, usize));

impl CoordinateOffset {
    pub fn rotate(&self) -> Self {
        let (a_direction, a) = self.0;
        let (b_direction, b) = self.1;

        CoordinateOffset((a_direction.rotate(), a), (b_direction.rotate(), b))
    }

    pub fn is_in_direction(&self, direction: &Direction) -> bool {
        self.0.0.eq(direction) || self.1.0.eq(direction)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Coordinate {
    x: usize,
    y: usize,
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

    pub fn x(&self) -> usize {
        self.x
    }

    pub fn y(&self) -> usize {
        self.y
    }

    pub fn distance(&self, other: &Self) -> CoordinateOffset {
        let distance_x = (self.x as isize) - (other.x as isize);
        let offset_x = if distance_x.is_negative() { (Direction::Left, distance_x.abs() as usize) } else { (Direction::Right, distance_x as usize) };

        let distance_y = (self.y as isize) - (other.y as isize);
        let offset_y = if distance_y.is_negative() { (Direction::Down, distance_y.abs() as usize) } else { (Direction::Up, distance_y as usize) };

        CoordinateOffset(offset_x, offset_y)
    }

    pub fn apply_offset(&self, offset: &CoordinateOffset) -> Option<Self> {
        self.offset(&offset.0.0, &offset.0.1).and_then(|c| c.offset(&offset.1.0, &offset.1.1))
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

pub struct Grid<T: Copy> {
    rows: Vec<Vec<T>>,
}

impl<T: Copy> Grid<T> {
    pub fn new(rows: Vec<Vec<T>>) -> Self {
        Self { rows }
    }

    pub fn item_at(&self, coordinate: &Coordinate) -> Option<T> {
        self.rows
            .get(coordinate.y)
            .and_then(|row| row.get(coordinate.x))
            .copied()
    }

    pub fn max_y(&self) -> usize {
        self.rows.len() - 1
    }

    pub fn max_x(&self) -> usize {
        self.rows.first().unwrap().len() - 1
    }

    /// Top-to-bottom, left-to-right
    pub fn coordinates(&self) -> Vec<Coordinate> {
        (0..=self.max_y())
            .rev()
            .flat_map(|y| {
                (0..=self.max_x())
                    .map(|x| Coordinate::new(x, y))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}
