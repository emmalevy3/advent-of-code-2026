use std::collections::HashMap;
use std::collections::hash_map::Entry;

fn part1(input: &str) -> i64 {
    let program_array: Vec<char> = input.chars().collect();
    //let pattern: Vec<char> = "roygbv".chars().collect();
    let mut current_location: i64 = 0;
    let mut distance: i64 = 0;
    for instruction in program_array {
        match instruction {
            'r' => {
                distance += 6 - current_location;
                current_location = 0;
            }
            'o' => {
                if (1 - current_location).is_negative() || (1 - current_location == 0) {
                    distance += 7 - current_location;
                } else {
                    distance += 1 - current_location;
                };
                current_location = 1;
            }
            'y' => {
                if (2 - current_location).is_negative() || (2 - current_location == 0) {
                    distance += 8 - current_location;
                } else {
                    distance += 2 - current_location;
                };
                current_location = 2;
            }
            'g' => {
                if (3 - current_location).is_negative() || (3 - current_location == 0) {
                    distance += 9 - current_location;
                } else {
                    distance += 3 - current_location;
                };
                current_location = 3;
            }
            'b' => {
                if (4 - current_location).is_negative() || (4 - current_location == 0) {
                    distance += 10 - current_location;
                } else {
                    distance += 4 - current_location;
                };
                current_location = 4;
            }
            'v' => {
                if (5 - current_location).is_negative() || (5 - current_location == 0) {
                    distance += 11 - current_location;
                } else {
                    distance += 5 - current_location;
                };
                current_location = 5;
            }
            _ => {
                println!("non-matching character found");
            }
        }
    }
    //println!("{:?}", distance);
    distance
}

fn part2(input: &str) -> i64 {
    let program_array: Vec<char> = input.chars().collect();
    let mut instruction_hashmap = HashMap::<char, u64>::new();
    let program_length: i64 = program_array.len().try_into().unwrap();
    for instruction in program_array {
        let current_count = instruction_hashmap.entry(instruction).or_insert(0);
        *current_count += 1;
    }
    let mut current_location: i64 = 0;
    let mut distance: i64 = 0;
    let pattern: Vec<char> = "roygbv".chars().collect();
    let red_pattern: Vec<char> = "rvbgyo".chars().collect();
    let orange_pattern: Vec<char> = "orvbgy".chars().collect();
    let yellow_pattern: Vec<char> = "yorvbg".chars().collect();
    let green_pattern: Vec<char> = "gyorvb".chars().collect();
    let blue_pattern: Vec<char> = "bgyorv".chars().collect();
    let violet_pattern: Vec<char> = "vbgyor".chars().collect();
    for _x in 0..program_length {
        match current_location {
            0 => {
                for (index, color) in red_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            1 => {
                for (index, color) in orange_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            2 => {
                for (index, color) in yellow_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            3 => {
                for (index, color) in green_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            4 => {
                for (index, color) in blue_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            5 => {
                for (index, color) in violet_pattern.clone().into_iter().enumerate() {
                    if instruction_hashmap.contains_key(&color) {
                        let index_i64: i64 = index.try_into().unwrap();
                        distance += 6 - index_i64;
                        current_location = pattern
                            .iter()
                            .position(|&colorvalue| colorvalue == color)
                            .unwrap()
                            .try_into()
                            .unwrap();
                        let Entry::Occupied(mut count) = instruction_hashmap.entry(color) else {
                            panic!()
                        };
                        if *count.get() == 1 {
                            count.remove();
                        } else {
                            *count.get_mut() -= 1;
                        }
                        break;
                    } else {
                        continue;
                    }
                }
            }
            _ => {
                println!("non-matching location found");
            }
        }
    }
    //println!("{:?}", instruction_hashmap);
    distance
}

fn main() {
    let input =
        std::fs::read_to_string("inputs/02.txt").expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/02-example.txt").unwrap()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 16);
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), 33);
    }
}
