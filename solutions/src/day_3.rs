use crate::DaySolution;
use utils::grid::{CoordinateOffset, Direction, Grid};

pub struct DayThreeSolution;

impl DayThreeSolution {
    fn create_grid(&self, input: &String) -> Grid<bool> {
        let rows = input
            .lines()
            .rev()
            .map(|line| {
                line.chars()
                    .map(|c| {
                        match c {
                            '.' => Some(false),
                            '#' => Some(true),
                            _ => None,
                        }
                        .unwrap()
                    })
                    .collect()
            })
            .collect();
        Grid::new(rows)
    }
}

impl DaySolution for DayThreeSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        let grid = self.create_grid(input);
        let all_coordinates = grid.coordinates();
        let anchors = all_coordinates
            .iter()
            .filter(|coordinate| grid.item_at(coordinate).unwrap_or(false))
            .collect::<Vec<_>>();

        anchors
            .iter()
            .map(|anchor| {
                let max_offset = grid.max_x() - anchor.x();

                (0..max_offset)
                    .map(|offset| offset + 1)
                    .filter(|offset| {
                        anchor
                            .offset(&Direction::Right, offset)
                            .and_then(|c| grid.item_at(&c))
                            .unwrap_or(false)
                    })
                    .filter(|offset| {
                        anchor
                            .offset(&Direction::Down, offset)
                            .and_then(|c| grid.item_at(&c))
                            .unwrap_or(false)
                    })
                    .filter(|offset| {
                        anchor
                            .offset(&Direction::Down, offset)
                            .and_then(|c| c.offset(&Direction::Right, offset))
                            .and_then(|c| grid.item_at(&c))
                            .unwrap_or(false)
                    })
                    .count() as u64
            })
            .sum()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        let grid = self.create_grid(input);
        let all_coordinates = grid.coordinates();
        let anchors = all_coordinates
            .iter()
            .filter(|coordinate| grid.item_at(coordinate).unwrap_or(false))
            .collect::<Vec<_>>();

        anchors
            .iter()
            .map(|anchor| {
                let max_offset_x = grid.max_x() - anchor.x();
                let max_offset_y = anchor.y();

                (0..max_offset_x)
                    .map(|x| x + 1)
                    .flat_map(|offset_x| {
                        (0..=max_offset_y)
                            .map(|offset_y| {
                                CoordinateOffset(
                                    (Direction::Right, offset_x),
                                    (Direction::Down, offset_y),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .filter_map(|offset| {
                        anchor
                            .apply_offset(&offset)
                            .filter(|c| grid.item_at(c).unwrap_or(false))
                            .map(|c| (c, offset))
                    })
                    .filter_map(|(c, o)| {
                        let offset = o.rotate();
                        c.apply_offset(&offset)
                            .filter(|c| grid.item_at(c).unwrap_or(false))
                            .map(|c| (c, offset))
                    })
                    .filter_map(|(c, o)| {
                        let offset = o.rotate();
                        c.apply_offset(&offset)
                            .filter(|c| grid.item_at(c).unwrap_or(false))
                            .map(|c| (c, offset))
                    })
                    .count() as u64
            })
            .sum()
    }
}

#[cfg(test)]
mod day_3_tests {
    use super::*;

    #[test]
    fn solves_part_one_example_one() {
        let input = "#...#
.....
.....
.....
#...#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_two() {
        let input = ".#..#
.....
.....
.#..#
.....";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_three() {
        let input = ".....
.....
.##..
.##..
.....";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_four() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_five() {
        let input = "#..#
.##.
.##.
#..#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    #[test]
    fn solves_part_one_example_six() {
        let input = "#...#
.....
..#.#
.....
#.#.#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    #[test]
    fn solves_part_one_example_seven() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    #[test]
    fn solves_part_one_example_eight() {
        let input = ".##..
.##.#
.....
#.##.
..##.";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    #[test]
    fn solves_part_one_example_nine() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 5);
    }

    #[test]
    fn solves_part_one_example_ten() {
        let input = "#####
#####
#####
#####
#####";
        let result = DayThreeSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 30);
    }

    #[test]
    fn solves_part_two_example_one() {
        let input = "#...#
.....
.....
.....
#...#";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_two_example_two() {
        let input = ".#...
....#
.....
#....
...#.";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_two_example_three() {
        let input = "..#..
.....
#...#
.....
..#..";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_two_example_four() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_two_example_five() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 6);
    }

    #[test]
    fn solves_part_two_example_six() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 6);
    }

    #[test]
    fn solves_part_two_example_seven() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 5);
    }

    #[test]
    fn solves_part_two_example_eight() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let result = DayThreeSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 196);
    }
}
