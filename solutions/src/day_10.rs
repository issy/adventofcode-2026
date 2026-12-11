use crate::DaySolution;
use std::collections::{HashMap, HashSet, VecDeque};
use utils::grid::{Coordinate, Direction, Grid, GridOverrideWrapper};

fn all_possible(
    robot_ids: Vec<RobotId>,
    shelter_ids: Vec<&ShelterId>,
    allowed_pairs: Vec<(RobotId, &ShelterId)>,
) -> Vec<Vec<(RobotId, ShelterId)>> {
    let mut results = vec![];
    let mut queue = VecDeque::<(Vec<(RobotId, ShelterId)>, &[RobotId], Vec<&ShelterId>)>::new();
    queue.push_back((vec![], &robot_ids, shelter_ids));

    while let Some((mut current, remaining_robot_ids, remaining_shelter_ids)) = queue.pop_front() {
        if remaining_robot_ids.is_empty() {
            results.push(current);
            continue;
        }
        let robot_id = remaining_robot_ids[0];
        for &(_, shelter_id) in allowed_pairs.iter().filter(|(a, _)| *a == robot_id) {
            current.push((robot_id, shelter_id.clone()));
            let next_shelter_ids = remaining_shelter_ids
                .iter()
                .copied()
                .filter(|s| s != &shelter_id)
                .collect::<Vec<_>>();
            queue.push_back((current.clone(), &remaining_robot_ids[1..], next_shelter_ids));
            current.pop();
        }
    }
    results
}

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

#[derive(Debug, Clone)]
struct RobotMoveInstructions {
    items: Vec<HashMap<RobotId, Coordinate>>,
}

impl RobotMoveInstructions {
    fn new(starting_point: HashMap<RobotId, Coordinate>) -> Self {
        Self {
            items: vec![starting_point],
        }
    }

    // Returns true if it's a valid push
    fn push(&mut self, item: HashMap<RobotId, Coordinate>) -> bool {
        for i in self.items.iter() {
            let mut all_match = false;
            for (key, value) in i.iter() {
                if item.get(key).filter(|&v| v.eq(value)).is_none() {
                    all_match = false;
                    break;
                }
            }
            if all_match {
                return false
            }
        }
        self.items.push(item);
        true
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn current(&self) -> &HashMap<RobotId, Coordinate> {
        self.items.last().unwrap()
    }

    fn start(&self) -> &HashMap<RobotId, Coordinate> {
        self.items.first().unwrap()
    }
}

#[derive(Debug, Clone)]
struct RobotMover {
    grid: Grid<Tile>,
    instructions: RobotMoveInstructions,
}

impl RobotMover {
    fn new(grid: Grid<Tile>) -> Self {
        let robot_locations = grid
            .items()
            .enumerate()
            .filter(|(_, (item, coordinate))| matches!(item, Tile::Robot))
            .map(|(index, (_, coordinate))| (RobotId(index), coordinate))
            .collect::<HashMap<_, _>>();
        let mut override_wrapper = GridOverrideWrapper::new(&grid);
        robot_locations
            .values()
            .for_each(|coordinate| override_wrapper.insert(*coordinate, Tile::Path));
        Self {
            grid: override_wrapper.to_new_grid(),
            instructions: RobotMoveInstructions::new(robot_locations),
        }
    }

    fn generate_all_moves(&self) -> Vec<Self> {
        Direction::all()
            .filter_map(|direction| {
                let new_locations = self
                    .instructions
                    .current()
                    .iter()
                    .map(|(&robot_id, &coordinate)| {
                        let neighbour_coordinate = coordinate.offset(&direction, &1).unwrap();
                        let neighbour_item = self.grid.item_at(&neighbour_coordinate).unwrap();
                        if !matches!(neighbour_item, Tile::Crystal) {
                            (robot_id, neighbour_coordinate)
                        } else {
                            (robot_id, coordinate)
                        }
                    })
                    .collect::<HashMap<_, _>>();
                if new_locations.len() != new_locations.values().collect::<HashSet<_>>().len() {
                    return None;
                }
                let mut new_instructions = self.instructions.clone();
                let valid_push = new_instructions.push(new_locations.clone());
                if !valid_push {
                    return None;
                }
                println!("Instructions len: {}", new_instructions.len());
                Some(Self {
                    grid: self.grid.clone(),
                    instructions: new_instructions,
                })
            })
            .collect::<Vec<_>>()
    }

    fn settled(&self) -> bool {
        self.instructions
            .current()
            .iter()
            .all(|(_, c)| matches!(self.grid.item_at(c).unwrap(), Tile::Shelter))
            && self.instructions.len() > 1
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
struct RobotId(usize);

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct ShelterId(usize);

type Cost = usize;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct RobotShelterKey(RobotId, ShelterId);

#[derive(Debug)]
struct Region {
    grid: Grid<Tile>,
    robot_locations: HashMap<RobotId, Coordinate>,
    shelter_locations: HashMap<ShelterId, Coordinate>,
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
            robot_locations: robot_locations
                .iter()
                .enumerate()
                .map(|(id, coordinate)| (RobotId(id), *coordinate))
                .collect(),
            shelter_locations: shelter_locations
                .iter()
                .enumerate()
                .map(|(id, coordinate)| (ShelterId(id), *coordinate))
                .collect(),
        }
    }

    fn robot_ids(&self) -> impl Iterator<Item = RobotId> {
        self.robot_locations.keys().copied()
    }

    fn shelter_ids(&self) -> impl Iterator<Item = &ShelterId> {
        self.shelter_locations.keys()
    }

    fn find_shelter_id_for(&self, coordinate: &Coordinate) -> Option<&ShelterId> {
        self.shelter_locations
            .iter()
            .find(|(_, c)| c.eq(&coordinate))
            .map(|(index, _)| index)
    }

    /// Find all available paths to shelters for a given robot ID
    fn find_shelter_paths(&self, robot_id: RobotId) -> HashMap<&ShelterId, Cost> {
        let start = self.robot_locations.get(&robot_id).unwrap();
        let mut paths = Vec::new();
        let mut paths_to_follow = VecDeque::from([WalkedPath::new(*start)]);
        while let Some(path) = paths_to_follow.pop_front() {
            let position = path.last();
            let possible_coordinates = Direction::all()
                .filter_map(|d| position.offset(&d, &1))
                .collect::<Vec<_>>();
            for (tile, coordinate) in possible_coordinates
                .iter()
                .filter(|c| !path.has_seen(c))
                .map(|c| (self.grid.item_at(&c).unwrap(), c))
                .filter(|(item, _)| !matches!(item, Tile::Crystal))
            {
                let new_path = path.branch(*coordinate);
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
        let robot_id_shelter_costs = self
            .robot_ids()
            .map(|robot_id| (robot_id, self.find_shelter_paths(robot_id)))
            .collect::<HashMap<RobotId, HashMap<&ShelterId, Cost>>>();

        let robot_id_to_shelter_costs = robot_id_shelter_costs
            .iter()
            .to_owned()
            .flat_map(|(robot_id, shelter_costs)| {
                shelter_costs
                    .iter()
                    .map(move |(shelter_id, cost)| (RobotShelterKey(*robot_id, **shelter_id), cost))
            })
            .collect::<HashMap<_, _>>();

        let allowed_pairs = robot_id_shelter_costs
            .iter()
            .flat_map(|(robot_id, shelter_costs)| {
                shelter_costs
                    .keys()
                    .map(|shelter_id| (robot_id.clone(), *shelter_id))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        all_possible(
            self.robot_ids().collect(),
            self.shelter_ids().collect(),
            allowed_pairs,
        )
        .iter()
        .filter(|variant| {
            variant.iter().all(|(robot_id, shelter_id)| {
                robot_id_to_shelter_costs.contains_key(&RobotShelterKey(*robot_id, *shelter_id))
            })
        })
        .map(|variant| {
            variant
                .iter()
                .map(|(robot_id, shelter_id)| {
                    robot_id_to_shelter_costs
                        .get(&RobotShelterKey(*robot_id, *shelter_id))
                        .unwrap() as &usize
                })
                .sum()
        })
        .min()
        .unwrap()
    }

    fn find_shortest_path_for_all(&self) -> usize {
        let mut paths: Vec<usize> = vec![];
        let mut queue = VecDeque::from([RobotMover::new(self.grid.clone())]);
        while let Some(mover) = queue.pop_front() {
            let all_possible_moves = mover.generate_all_moves();
            if all_possible_moves.is_empty() {
                continue;
            }
            println!("Pushing {} moves", all_possible_moves.len());
            for mov in all_possible_moves {
                queue.push_back(mov);
            }
        }
        *paths.iter().min().unwrap()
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
        parse_regions(input)
            .into_iter()
            .map(|r| r.find_shortest_path_for_all() as u64)
            .product()
    }
}

#[cfg(test)]
mod day_10_tests {
    use crate::DaySolution;
    use crate::day_10::DayTenSolution;
    use utils::test::require_test_input;

    #[test]
    fn solves_part_one() {
        let input = require_test_input(10);
        let result = DayTenSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 48384);
    }

    // #[test]
    fn solves_part_two_region_one() {
        let input = require_test_input(10);
        let whole_input = input.split("\n\n").collect::<Vec<_>>();
        let first_region = whole_input.first().unwrap();
        let result = DayTenSolution.solve_part_two(&first_region.to_string());
        assert_eq!(result, 21);
    }

    // #[test]
    fn solves_part_two() {
        let input = require_test_input(10);
        let result = DayTenSolution.solve_part_two(&input);
        assert_eq!(result, 11424);
    }
}
