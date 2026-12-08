use crate::DaySolution;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::{Div, Index};
use utils::grid::{Coordinate, CoordinateOffset};

fn halfway_point_of(a: &Coordinate, b: &Coordinate) -> Coordinate {
    let x_pair = vec![a.x, b.x];
    let x_max = x_pair.iter().max().unwrap();
    let x_min = x_pair.iter().min().unwrap();
    let x_delta = (x_max - x_min).div(2);
    let x = x_max - x_delta;

    let y_pair = vec![a.y, b.y];
    let y_max = y_pair.iter().max().unwrap();
    let y_min = y_pair.iter().min().unwrap();
    let y_delta = (y_max - y_min).div(2);
    let y = y_max - y_delta;

    Coordinate::new(x, y)
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum LocationDescription {
    At(Coordinate),
    RelativeTo(CoordinateOffset, String),
    Between(String, String),
}

impl LocationDescription {
    fn parse(value: String) -> Self {
        if value.starts_with("at ") {
            let digits = value
                .trim_start_matches("at ")
                .split(",")
                .map(|d| d.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(digits.len(), 2);
            Self::At(Coordinate::new(*digits.index(0), *digits.index(1)))
        } else if value.starts_with("between ") {
            let labels = value
                .trim_start_matches("between ")
                .split(" and ")
                .map(|l| l.to_string())
                .collect::<Vec<_>>();
            assert_eq!(labels.len(), 2);
            Self::Between(labels[0].clone(), labels[1].clone())
        } else {
            let split = value.split(" from ").collect::<Vec<_>>();
            assert_eq!(split.len(), 2);
            let coordinate_offsets = split
                .index(0)
                .split(",")
                .map(|d| d.parse().unwrap())
                .collect::<Vec<isize>>();
            assert_eq!(coordinate_offsets.len(), 2);
            let label = split.index(1);
            Self::RelativeTo(
                CoordinateOffset::new(*coordinate_offsets.index(0), *coordinate_offsets.index(1)),
                label.to_string(),
            )
        }
    }

    fn dependencies(&self) -> Vec<&String> {
        match self {
            LocationDescription::At(_) => vec![],
            LocationDescription::RelativeTo(_, l) => vec![l],
            LocationDescription::Between(a, b) => vec![a, b],
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct Location {
    name: String,
    description: LocationDescription,
}

impl Location {
    fn parse(value: String) -> Self {
        let split = value.split(" is ").collect::<Vec<_>>();
        Self {
            name: split.get(0).unwrap().to_string(),
            description: LocationDescription::parse(split.get(1).unwrap().to_string()),
        }
    }
}

pub struct DaySevenSolution;

impl DaySevenSolution {
    fn parse(&self, input: &String) -> HashMap<String, HashSet<LocationDescription>> {
        input
            .lines()
            .map(|line| Location::parse(line.to_string()))
            .fold(HashMap::new(), |mut acc, curr| {
                acc.entry(curr.name)
                    .or_insert(HashSet::new())
                    .insert(curr.description);
                acc
            })
    }
}

impl DaySolution<Coordinate> for DaySevenSolution {
    fn solve_part_one(&self, input: &String) -> Coordinate {
        let locations = self.parse(input);
        let mut known_locations: HashMap<String, Coordinate> = HashMap::new();

        let mut locations_to_follow: VecDeque<_> = vec!["SHOVEL"].into();
        while !known_locations.contains_key(&"SHOVEL".to_string()) {
            let Some(current_location_label) = locations_to_follow.pop_front() else {
                break;
            };
            let descriptions = locations.get(current_location_label).unwrap();

            let dependencies = descriptions
                .iter()
                .flat_map(|d| d.dependencies())
                .collect::<HashSet<_>>();
            let needed_dependencies = dependencies
                .iter()
                .filter(|d| !known_locations.contains_key(&d.to_string()))
                .collect::<HashSet<_>>();
            if !needed_dependencies.is_empty() {
                locations_to_follow.push_front(current_location_label);
                for d in needed_dependencies {
                    locations_to_follow.push_front(d);
                }
                continue;
            }

            for d in descriptions {
                match d {
                    LocationDescription::At(c) => {
                        known_locations.insert(current_location_label.to_string(), *c);
                    }
                    LocationDescription::RelativeTo(offset, label) => {
                        let ref_coordinate = known_locations[label];
                        let actual_coordinate = ref_coordinate
                            .apply_offset(offset)
                            .expect("Offset produced out of bounds coordinate");
                        known_locations
                            .insert(current_location_label.to_string(), actual_coordinate);
                    }
                    LocationDescription::Between(a, b) => {
                        let a = known_locations.get(a).unwrap();
                        let b = known_locations.get(b).unwrap();
                        let coordinate = halfway_point_of(a, b);
                        known_locations.insert(current_location_label.to_string(), coordinate);
                    }
                }
            }
        }
        *known_locations.get(&"SHOVEL".to_string()).unwrap()
    }

    fn solve_part_two(&self, input: &String) -> Coordinate {
        let location_descriptions = input
            .lines()
            .map(|line| Location::parse(line.to_string()))
            .collect::<Vec<_>>();
        let num_labels = location_descriptions
            .iter()
            .flat_map(|d| {
                let mut f = d.description.dependencies();
                f.push(&d.name);
                f
            })
            .collect::<HashSet<_>>()
            .len();
        let mut known_locations = HashMap::<String, Coordinate>::new();

        location_descriptions
            .iter()
            .filter_map(|l| match l.description {
                LocationDescription::At(c) => Some((&l.name, c)),
                _ => None,
            })
            .for_each(|(k, c)| {
                known_locations.insert(k.to_string(), c);
            });

        let mut descriptions_to_follow = location_descriptions
            .iter()
            .cloned()
            .filter(|l| match l.description {
                LocationDescription::At(_) => false,
                _ => true,
            })
            .collect::<VecDeque<_>>();

        let mut counter = 0;
        let mut iterations = 0;
        println!("Size: {}", location_descriptions.len());

        let mut seen = HashMap::new();

        while !descriptions_to_follow.is_empty() {
            if counter % location_descriptions.len() == 0 {
                iterations += 1;
                println!("Iterations: {}", iterations);
            }
            counter += 1;
            let location = descriptions_to_follow.pop_front().unwrap();
            let have_location = known_locations.contains_key(&location.name);
            let have_all_dependencies = location
                .description
                .dependencies()
                .iter()
                .all(|key| known_locations.contains_key(&key.to_string()));
            if have_location && have_all_dependencies {
                // We have all the information already
                continue;
            }

            let seen_count = seen.entry(location.name.to_string()).or_insert(0);
            if seen_count.gt(&&mut 3) {
                continue;
            }
            *seen_count += 1;

            match location.description {
                LocationDescription::At(coordinate) => {
                    known_locations.insert(location.name, coordinate);
                }
                LocationDescription::RelativeTo(offset, ref name_a) => {
                    // A
                    //   X
                    // If we have X, we can infer A
                    // If we have A, we can infer X

                    let have_a = known_locations.contains_key(name_a);
                    let have_x = known_locations.contains_key(&location.name);

                    if have_x {
                        let x = known_locations.get(&location.name).unwrap();
                        let a = x
                            .apply_offset(&offset)
                            .expect("Offset produced out of bounds coordinate");
                        known_locations.insert(name_a.to_string(), a);
                    } else if have_a {
                        let new_description =
                            LocationDescription::RelativeTo(offset.invert(), location.name.clone());
                        let new_location = Location {
                            name: name_a.to_string(),
                            description: new_description,
                        };
                        descriptions_to_follow.push_front(new_location);
                    }
                }
                LocationDescription::Between(ref name_a, ref name_b) => {
                    // A
                    //   X
                    //     B
                    // If we have A,X || X,B
                    // We can infer B || A from the offset of A,X || X,B
                    let have_a = known_locations.contains_key(name_a);
                    let have_x = known_locations.contains_key(&location.name);
                    let have_b = known_locations.contains_key(name_b);
                    if have_a && have_x && have_b {
                        // Nothing to do
                    } else if have_a && have_b {
                        // Solve halfway point
                        let actual_coordinate = halfway_point_of(
                            known_locations.get(name_a).unwrap(),
                            known_locations.get(name_b).unwrap(),
                        );
                        known_locations.insert(location.name, actual_coordinate);
                    } else if have_a && have_x {
                        // A - X = B
                        let a = known_locations.get(name_a).unwrap();
                        let x = known_locations.get(&location.name).unwrap();
                        let b = x
                            .apply_offset(&a.distance(x))
                            .expect("Offset produced out of bounds coordinate");
                        known_locations.insert(name_b.to_string(), b);
                    } else if have_x && have_b {
                        // X - B = A
                        let b = known_locations.get(name_b).unwrap();
                        let x = known_locations.get(&location.name).unwrap();
                        let a = x
                            .apply_offset(&b.distance(x))
                            .expect("Offset produced out of bounds coordinate");
                        known_locations.insert(name_a.to_string(), a);
                    } else {
                        // We don't have any of them
                        // Check back later
                        descriptions_to_follow.push_back(location);
                    }
                }
            }
        }
        println!(
            "Resolved {} coordinates from {} descriptions and {} labels",
            known_locations.len(),
            location_descriptions.len(),
            num_labels
        );

        *known_locations.get(&"X".to_string()).unwrap()

        // let all_locations = known_locations.values().collect::<HashSet<_>>();
        // let mut candidates = known_locations.values().collect::<Vec<_>>();
        // let mut radius = 1;
        //
        // let min_x = all_locations.iter().map(|c| c.x).min().unwrap();
        // let max_x = all_locations.iter().map(|c| c.x).max().unwrap();
        // let min_y = all_locations.iter().map(|c| c.y).min().unwrap();
        // let max_y = all_locations.iter().map(|c| c.y).max().unwrap();
        //
        // while candidates.len() > 2 {
        //     println!("Filtering {} candidates r={}", candidates.len(), radius);
        //     candidates = candidates
        //         .iter()
        //         .filter(|c| {
        //             vec![
        //                 CoordinateOffset::new(radius, radius),
        //                 CoordinateOffset::new(radius, -radius),
        //                 CoordinateOffset::new(-radius, radius),
        //                 CoordinateOffset::new(-radius, -radius),
        //             ]
        //             .iter()
        //             .all(|offset| {
        //                 let Some(b) = c.apply_offset(offset) else {
        //                     return false;
        //                 };
        //                 let within_bounds =
        //                     b.x >= min_x && b.x <= max_x && b.y >= min_y && b.y <= max_y;
        //                 if !within_bounds {
        //                     return false;
        //                 }
        //                 if all_locations.contains(&b) {
        //                     return false;
        //                 }
        //                 true
        //             })
        //         })
        //         .map(|c| *c)
        //         .collect::<Vec<&Coordinate>>();
        //     radius += 1;
        // }
        // **candidates.first().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use utils::grid::Direction;

    #[test]
    fn can_parse_locations() {
        assert_eq!(
            Location::parse("A is at 10606,13707".to_string()),
            Location {
                name: "A".to_string(),
                description: LocationDescription::At(Coordinate::new(10606, 13707))
            }
        );
        assert_eq!(
            Location::parse("B is +17,-161 from A".to_string()),
            Location {
                name: "B".to_string(),
                description: LocationDescription::RelativeTo(
                    CoordinateOffset((Direction::Right, 17), (Direction::Down, 161)),
                    "A".to_string()
                )
            }
        );
        assert_eq!(
            Location::parse("C is -91,+60 from D".to_string()),
            Location {
                name: "C".to_string(),
                description: LocationDescription::RelativeTo(
                    CoordinateOffset((Direction::Left, 91), (Direction::Up, 60)),
                    "D".to_string()
                )
            }
        );
        assert_eq!(
            Location::parse("E is at 10379,13888".to_string()),
            Location {
                name: "E".to_string(),
                description: LocationDescription::At(Coordinate::new(10379, 13888))
            }
        );
        assert_eq!(
            Location::parse("G is +0,-0 from H".to_string()),
            Location {
                name: "G".to_string(),
                description: LocationDescription::RelativeTo(
                    CoordinateOffset((Direction::Right, 0), (Direction::Up, 0)),
                    "H".to_string()
                )
            }
        );
        assert_eq!(
            Location::parse("SHOVEL is between F and C".to_string()),
            Location {
                name: "SHOVEL".to_string(),
                description: LocationDescription::Between("F".to_string(), "C".to_string())
            }
        );
        assert_eq!(
            Location::parse("F is at 9960,13817".to_string()),
            Location {
                name: "F".to_string(),
                description: LocationDescription::At(Coordinate::new(9960, 13817))
            }
        );
        assert_eq!(
            Location::parse("D is between E and B".to_string()),
            Location {
                name: "D".to_string(),
                description: LocationDescription::Between("E".to_string(), "B".to_string())
            }
        );
    }

    #[test]
    fn can_find_halfway_point() {
        assert_eq!(
            halfway_point_of(
                &Coordinate::new(9960, 13817),
                &Coordinate::new(10410, 13777)
            ),
            Coordinate::new(10185, 13797)
        );
    }

    #[test]
    fn solves_part_one() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let result = DaySevenSolution.solve_part_one(&input.to_string());
        assert_eq!(result, Coordinate::new(10185, 13797));
    }

    // #[test]
    fn solves_part_two() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let result = DaySevenSolution.solve_part_two(&input.to_string());
        assert_eq!(result, Coordinate::new(0, 0));
    }
}
