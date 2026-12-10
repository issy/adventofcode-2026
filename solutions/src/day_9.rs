use crate::DaySolution;
use std::fmt::Display;
use utils::grid::{Coordinate, Direction, Grid, GridOverrideWrapper};

fn calculate_cost_for_grid(grid: Grid<Tile>) -> usize {
    grid.items()
        .map(|(tile, coordinate)| tile.cost(coordinate.x, grid.max_y - coordinate.y))
        .sum()
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeftCorner,
    TopRightCorner,
    BottomLeftCorner,
    BottomRightCorner,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Tile::Obstruction => "#",
            Tile::Damaged => ".",
            Tile::Vertical => "|",
            Tile::Horizontal => "-",
            Tile::TopLeftCorner => "F",
            Tile::TopRightCorner => "7",
            Tile::BottomLeftCorner => "L",
            Tile::BottomRightCorner => "J",
        }
        .to_string();
        write!(f, "{}", str)
    }
}

impl Tile {
    fn parse(c: char) -> Option<Self> {
        match c {
            '#' => Some(Self::Obstruction),
            '.' => Some(Self::Damaged),
            '|' => Some(Self::Vertical),
            '-' => Some(Self::Horizontal),
            'F' => Some(Self::TopLeftCorner),
            '7' => Some(Self::TopRightCorner),
            'L' => Some(Self::BottomLeftCorner),
            'J' => Some(Self::BottomRightCorner),
            _ => None,
        }
    }

    fn base_cost(&self) -> usize {
        match self {
            Self::Obstruction | Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeftCorner => 5,
            Self::TopRightCorner => 7,
            Self::BottomLeftCorner => 11,
            Self::BottomRightCorner => 13,
        }
    }

    fn position_factor(
        &self,
        distance_from_left_edge: usize,
        distance_from_top_edge: usize,
    ) -> usize {
        (distance_from_left_edge * 1000) + distance_from_top_edge + 1
    }

    fn cost(&self, distance_from_left_edge: usize, distance_from_bottom_edge: usize) -> usize {
        self.base_cost() * self.position_factor(distance_from_left_edge, distance_from_bottom_edge)
    }
}

fn parse_grid(input: &String) -> Grid<Tile> {
    let rows = input
        .lines()
        .rev()
        .map(|line| line.chars().map(|c| Tile::parse(c).unwrap()).collect())
        .collect();
    Grid::new(rows)
}

fn solve_grid(grid: Grid<Tile>) -> Grid<Tile> {
    let mut overrides = GridOverrideWrapper::new(&grid);

    let mut solve_corner = |coordinate: Coordinate,
                            x_direction: Direction,
                            y_direction: Direction,
                            x_allowed: Tile,
                            y_allowed: Tile,
                            join_result: Tile| {
        let corner = grid.item_at(&coordinate).unwrap();
        if !matches!(corner, Tile::Damaged) {
            return;
        }
        let y_neighbour = overrides
            .get(&coordinate.offset(&y_direction, &1).unwrap())
            .unwrap();
        let x_neighbour = overrides
            .get(&coordinate.offset(&x_direction, &1).unwrap())
            .unwrap();

        let x_match =
            matches!(x_neighbour, Tile::Damaged | Tile::Horizontal) || x_neighbour == x_allowed;
        let y_match =
            matches!(y_neighbour, Tile::Damaged | Tile::Vertical) || y_neighbour == y_allowed;

        if x_match || y_match {
            overrides.insert(coordinate, join_result);
        }
    };

    solve_corner(
        Coordinate::new(0, 0),
        Direction::Up,
        Direction::Right,
        Tile::BottomRightCorner,
        Tile::TopLeftCorner,
        Tile::BottomLeftCorner,
    );
    solve_corner(
        Coordinate::new(grid.max_x, 0),
        Direction::Up,
        Direction::Left,
        Tile::BottomLeftCorner,
        Tile::TopRightCorner,
        Tile::BottomRightCorner,
    );
    solve_corner(
        Coordinate::new(0, grid.max_y),
        Direction::Down,
        Direction::Right,
        Tile::TopRightCorner,
        Tile::BottomLeftCorner,
        Tile::TopLeftCorner,
    );
    solve_corner(
        Coordinate::new(grid.max_x, grid.max_y),
        Direction::Down,
        Direction::Left,
        Tile::TopLeftCorner,
        Tile::BottomRightCorner,
        Tile::TopRightCorner,
    );

    // Obstructions on edges
    let mut solve_edge = |edge_coordinates: Vec<Coordinate>,
                          boundary_direction: Direction,
                          start_tile: Tile,
                          middle_tile: Tile,
                          end_tile: Tile| {
        let segments = edge_coordinates
            .split(|c| {
                let item = overrides.get(c).unwrap();
                item == Tile::Obstruction
            })
            .flat_map(|segment| {
                let mut segments: Vec<Vec<Coordinate>> = vec![];
                let mut current_chunk = vec![];
                for c in segment {
                    let item = overrides.get(c).unwrap();
                    if item == start_tile && !current_chunk.is_empty() {
                        segments.push(current_chunk.clone());
                        current_chunk = vec![];
                    }
                    current_chunk.push(*c);
                }
                segments
            })
            .collect::<Vec<_>>();
        for segment in segments {
            let segment = segment.iter().to_owned().collect::<Vec<_>>();
            if segment.len() < 2 {
                continue;
            } else if segment.len() == 2 {
                let a_coord = segment[0];
                let b_coord = segment[1];
                let a = overrides.get(&a_coord).unwrap();
                let b = overrides.get(&b_coord).unwrap();
                let start_obstructed = a_coord
                    .offset(&boundary_direction.opposite(), &1)
                    .and_then(|c| overrides.get(&c))
                    .filter(|t| matches!(t, Tile::Obstruction))
                    .is_some();
                let end_obstructed = b_coord
                    .offset(&boundary_direction.opposite(), &1)
                    .and_then(|c| overrides.get(&c))
                    .filter(|t| matches!(t, Tile::Obstruction))
                    .is_some();
                if start_obstructed || end_obstructed {
                    return;
                }
                if (matches!(a, Tile::Damaged) || a == start_tile)
                    && (matches!(b, Tile::Damaged) || b == end_tile)
                {
                    overrides.insert(*a_coord, start_tile);
                    overrides.insert(*b_coord, end_tile);
                }
            } else {
                let first_coord = segment.first().unwrap();
                if matches!(overrides.get(first_coord).unwrap(), Tile::Damaged) {
                    overrides.insert(**first_coord, start_tile);
                }
                let last_coord = segment.last().unwrap();
                if matches!(overrides.get(last_coord).unwrap(), Tile::Damaged) {
                    overrides.insert(**last_coord, end_tile);
                }
                for i in 1..(segment.len() - 1) {
                    let coord_prev = segment.get(i - 1).unwrap();
                    let coord_curr = segment.get(i).unwrap();
                    let coord_next = segment.get(i + 1).unwrap();
                    let item_prev = overrides.get(coord_prev).unwrap();
                    let item_curr = overrides.get(coord_curr).unwrap();
                    let item_next = overrides.get(coord_next).unwrap();
                    if (item_prev == start_tile || item_next == middle_tile)
                        && (item_next == end_tile || item_next == middle_tile)
                        && matches!(item_curr, Tile::Damaged)
                    {
                        overrides.insert(**coord_curr, middle_tile);
                    }
                }
            }
        }
    };

    for _ in 0..4 {
        solve_edge(
            (0..=grid.max_x)
                .map(|x| Coordinate::new(x, grid.max_y))
                .collect(),
            Direction::Up,
            Tile::TopLeftCorner,
            Tile::Horizontal,
            Tile::TopRightCorner,
        );
        solve_edge(
            (0..=grid.max_x).map(|x| Coordinate::new(x, 0)).collect(),
            Direction::Down,
            Tile::BottomLeftCorner,
            Tile::Horizontal,
            Tile::BottomRightCorner,
        );
        solve_edge(
            (0..=grid.max_y).map(|y| Coordinate::new(0, y)).collect(),
            Direction::Left,
            Tile::BottomLeftCorner,
            Tile::Vertical,
            Tile::TopLeftCorner,
        );
        solve_edge(
            (0..=grid.max_y)
                .map(|y| Coordinate::new(grid.max_x, y))
                .collect(),
            Direction::Right,
            Tile::BottomRightCorner,
            Tile::Vertical,
            Tile::TopRightCorner,
        );
    }

    overrides.to_new_grid()
}

pub struct DayNineSolution;

impl DaySolution for DayNineSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        todo!()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod day_9_tests {
    use super::*;

    #[test]
    fn can_calculate_cost_for_tile() {
        assert_eq!(Tile::BottomRightCorner.cost(2, 25 - 0), 26338);
    }

    #[test]
    fn can_calculate_cost_for_grid() {
        let input = "F-7
|#|
L-J";
        let grid = parse_grid(&input.to_string());
        assert_eq!(calculate_cost_for_grid(grid), 50104);
    }

    // #[test]
    fn can_solve_grid() {
        let input = "...#..
......
F...F.
L..7..
......
...#..";
        let grid = parse_grid(&input.to_string());
        assert_eq!(format!("{}", grid), input);

        let new_grid = solve_grid(grid);
        let new_grid_repr = format!("{}", new_grid);

        assert_ne!(new_grid_repr, input);

        let expected = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        print!(
            "Initial:\n{}\n\nNew:\n{}\n\nExpected:\n{}",
            input, new_grid_repr, expected
        );

        assert_eq!(new_grid_repr, expected);
    }
}
