use crate::DaySolution;
use std::collections::{HashMap, HashSet, VecDeque};
use tap::Tap;
use utils::grid::{Coordinate, Direction, Grid};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Tile {
    fn parse(c: char) -> Option<Self> {
        match c {
            '.' => Some(Tile::Path),
            '#' => Some(Tile::Crystal),
            '@' => Some(Tile::Robot),
            'S' => Some(Tile::Shelter),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct WalkedPath {
    seen_coordinates: Vec<Coordinate>,
}

impl WalkedPath {
    fn new(start_coordinate: Coordinate) -> Self {
        Self {
            seen_coordinates: vec![start_coordinate],
        }
    }

    fn from(seen_coordinates: Vec<Coordinate>) -> Self {
        Self { seen_coordinates }
    }

    fn branch(&self, coordinate: Coordinate) -> Self {
        let mut seen_coordinates = self.seen_coordinates.clone();
        seen_coordinates.push(coordinate);
        Self::from(seen_coordinates)
    }

    fn push(&mut self, coordinate: Coordinate) -> Result<(), ()> {
        if self.has_seen(&coordinate) {
            self.seen_coordinates.push(coordinate);
            return Ok(());
        }
        // Already seen coordinate
        return Err(());
    }

    fn has_seen(&self, coordinate: &Coordinate) -> bool {
        self.seen_coordinates.contains(coordinate)
    }

    fn last(&self) -> &Coordinate {
        self.seen_coordinates.last().unwrap()
    }

    fn len(&self) -> usize {
        self.seen_coordinates.len()
    }
}

type RobotId = usize;
type ShelterId = usize;
type Cost = usize;

#[derive(Debug)]
struct Region {
    grid: Grid<Tile>,
    robot_locations: Vec<Coordinate>,
    shelter_locations: Vec<Coordinate>,
}

impl Region {
    fn new(grid: Grid<Tile>) -> Self {
        let mut robot_locations = Vec::new();
        let mut shelter_locations = Vec::new();
        for (tile, coordinate) in grid.items() {
            if matches!(tile, Tile::Robot) {
                robot_locations.push(coordinate);
            } else if matches!(tile, Tile::Shelter) {
                shelter_locations.push(coordinate);
            }
        }
        Self {
            grid,
            robot_locations,
            shelter_locations,
        }
    }

    fn robot_ids(&self) -> impl Iterator<Item = RobotId> {
        self.robot_locations.iter().enumerate().map(|(id, _)| id)
    }

    fn shelter_ids(&self) -> impl Iterator<Item = ShelterId> {
        self.shelter_locations.iter().enumerate().map(|(id, _)| id)
    }

    fn find_shelter_id_for(&self, coordinate: &Coordinate) -> Option<ShelterId> {
        self.shelter_locations
            .iter()
            .enumerate()
            .find(|(_, c)| c.eq(&coordinate))
            .map(|(index, _)| index)
    }

    /// Find all available paths to shelters for a given robot ID
    fn find_shelter_paths(&self, robot_id: RobotId) -> HashMap<ShelterId, Cost> {
        let start = self.robot_locations[robot_id];
        let mut paths = Vec::new();
        let mut paths_to_follow = VecDeque::from([WalkedPath::new(start)]);
        while !paths_to_follow.is_empty() {
            let path = paths_to_follow.pop_front().unwrap();
            let position = path.last();
            for (tile, coordinate) in [
                position.offset(&Direction::Left, &1),
                position.offset(&Direction::Right, &1),
                position.offset(&Direction::Up, &1),
                position.offset(&Direction::Down, &1),
            ]
            .into_iter()
            .filter_map(|o| o)
            .filter(|c| !path.has_seen(c))
            .map(|c| (self.grid.item_at(&c).unwrap(), c))
            .filter(|(item, c)| !matches!(item, Tile::Crystal))
            {
                let new_path = path.branch(coordinate);
                if matches!(tile, Tile::Shelter) {
                    let shelter_id = self.find_shelter_id_for(&coordinate).unwrap();
                    paths.push((shelter_id, new_path.len() - 1));
                } else {
                    paths_to_follow.push_back(new_path);
                }
            }
        }
        let mut shelter_id_to_shortest_path = HashMap::new();
        for (shelter_id, path_cost) in paths {
            if shelter_id_to_shortest_path.contains_key(&shelter_id) {
                let entry = shelter_id_to_shortest_path.get(&shelter_id).unwrap();
                if entry > &path_cost {
                    shelter_id_to_shortest_path.insert(shelter_id, path_cost);
                }
            } else {
                shelter_id_to_shortest_path.insert(shelter_id, path_cost);
            }
        }
        shelter_id_to_shortest_path
    }

    fn find_lowest_cost(&self) -> usize {
        // (robot_id, shelter_id): cost
        let robot_id_to_shelter_costs = self
            .robot_ids()
            .flat_map(|robot_id| {
                self.find_shelter_paths(robot_id)
                    .into_iter()
                    .map(move |(shelter_id, cost)| ((robot_id, shelter_id), cost))
            })
            .collect::<HashMap<_, _>>();
        self.robot_ids()
            .map(|robot_id| {
                self.shelter_ids()
                    .map(move |shelter_id| (robot_id, shelter_id))
                    .collect::<Vec<_>>()
            })
            .filter(|variant| {
                variant.iter().all(|(robot_id, shelter_id)| {
                    robot_id_to_shelter_costs
                        .get(&(*robot_id, *shelter_id))
                        .is_some()
                })
            })
            .map(|variant| {
                variant
                    .iter()
                    .map(|(robot_id, shelter_id)| {
                        robot_id_to_shelter_costs
                            .get(&(*robot_id, *shelter_id))
                            .unwrap() as &usize
                    })
                    .sum()
            })
            .min()
            .unwrap()
    }
}

fn parse_region(input: &str) -> Region {
    let rows = input
        .lines()
        .rev()
        .map(|line| line.chars().map(|c| Tile::parse(c).unwrap()).collect())
        .collect();
    Region::new(Grid::new(rows))
}

fn parse_regions(input: &String) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| parse_region(region))
        .collect()
}

pub struct DayTenSolution;

impl DaySolution for DayTenSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        parse_regions(input)
            .into_iter()
            .map(|r| r.find_lowest_cost() as u64)
            .product()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod day_10_tests {
    use utils::test::require_test_input;
    use crate::day_10::DayTenSolution;
    use crate::DaySolution;

    #[test]
    fn solves_part_one() {
        let input = require_test_input(10);
        let result = DayTenSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 48384);
    }
}
