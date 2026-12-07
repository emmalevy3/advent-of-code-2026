use core::panic;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
enum Instruction {
    At {
        first_coordinate: i64,
        second_coordinate: i64,
    },
    From {
        second_node: String,
        change_one: i64,
        change_two: i64,
    },
    Between {
        second_node: String,
        third_node: String,
    },
}

fn interpret_instruction(
    input_line: &str,
    instructions_hashmap: &mut HashMap<String, Vec<Instruction>>,
) {
    let split_line: Vec<&str> = input_line.split(" is ").collect();
    let node: &str = split_line[0];
    match split_line[1] {
        split if split_line[1].contains("at") => {
            let second_split: &str = split.split(" ").last().unwrap();
            let mut third_split = second_split.split(",");
            let first_coordinate: i64 = third_split.next().unwrap().parse::<i64>().unwrap();
            let second_coordinate: i64 = third_split.next().unwrap().parse::<i64>().unwrap();
            let at = Instruction::At {
                first_coordinate,
                second_coordinate,
            };
            instructions_hashmap
                .entry(node.to_string())
                .or_default()
                .push(at);
        }
        split if split_line[1].contains("from") => {
            let mut second_split = split.split(" from ");
            let mut third_split = second_split.next().unwrap().split(",");
            let third_split_change_one = third_split.next().unwrap().parse::<i64>().unwrap();
            let third_split_change_two = third_split.next().unwrap().parse::<i64>().unwrap();
            let second_node = second_split.next().unwrap();
            let from = Instruction::From {
                second_node: (second_node.to_string()),
                change_one: (third_split_change_one),
                change_two: (third_split_change_two),
            };
            instructions_hashmap
                .entry(node.to_string())
                .or_default()
                .push(from);
        }
        split if split_line[1].contains("between") => {
            let second_split = split.split("tween ").last().unwrap();
            let mut third_split = second_split.split(" and ");
            let second_node = third_split.next().unwrap();
            let third_node = third_split.next().unwrap();
            let between = Instruction::Between {
                second_node: (second_node.to_string()),
                third_node: (third_node.to_string()),
            };
            instructions_hashmap
                .entry(node.to_string())
                .or_default()
                .push(between);
        }
        _ => panic!(),
    }
}

fn find_node(
    node: &str,
    instructions_hashmap: &HashMap<String, Vec<Instruction>>,
    nodes_in_progress: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    if nodes_in_progress.contains(node) {
        return None;
    }
    nodes_in_progress.insert(node.to_string());
    let forward_result = if let Some(instructions) = instructions_hashmap.get(node) {
        instructions.iter().find_map(|instruction| {
            find_node_forward(instruction, instructions_hashmap, nodes_in_progress)
        })
    } else {
        None
    };
    let final_result = if forward_result.is_some() {
        forward_result
    } else {
        find_node_in_reverse(node, instructions_hashmap, nodes_in_progress)
    };
    nodes_in_progress.remove(node);
    final_result
}

fn find_node_forward(
    instruction: &Instruction,
    instructions_hashmap: &HashMap<String, Vec<Instruction>>,
    nodes_in_progress: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    match instruction {
        Instruction::At {
            first_coordinate,
            second_coordinate,
        } => Some((*first_coordinate, *second_coordinate)),
        Instruction::From {
            second_node,
            change_one,
            change_two,
        } => {
            let second_node_coordinates =
                find_node(&second_node, instructions_hashmap, nodes_in_progress)?;
            Some((
                (second_node_coordinates.0 + change_one),
                (second_node_coordinates.1 + change_two),
            ))
        }
        Instruction::Between {
            second_node,
            third_node,
        } => {
            let second_node_coordinates =
                find_node(&second_node, instructions_hashmap, nodes_in_progress)?;
            let third_node_coordinates =
                find_node(&third_node, instructions_hashmap, nodes_in_progress)?;
            Some((
                ((second_node_coordinates.0 + third_node_coordinates.0) / 2),
                ((second_node_coordinates.1 + third_node_coordinates.1) / 2),
            ))
        }
    }
}

fn find_node_in_reverse(
    node: &str,
    instructions_hashmap: &HashMap<String, Vec<Instruction>>,
    nodes_in_progress: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    for (mapped_node, instructions) in instructions_hashmap {
        for instruction in instructions {
            match instruction {
                Instruction::At { .. } => continue,
                Instruction::From {
                    second_node,
                    change_one,
                    change_two,
                } => {
                    if second_node == node {
                        if let Some(mapped_node_coordinates) =
                            find_node(mapped_node, instructions_hashmap, nodes_in_progress)
                        {
                            return Some((
                                (mapped_node_coordinates.0 - change_one),
                                (mapped_node_coordinates.1 - change_two),
                            ));
                        } else {
                            continue;
                        }
                    }
                }
                Instruction::Between {
                    second_node,
                    third_node,
                } => {
                    if second_node == node {
                        let Some(third_node_coordinates) =
                            find_node(third_node, instructions_hashmap, nodes_in_progress)
                        else {
                            continue;
                        };
                        let Some(mapped_node_coordinates) =
                            find_node(mapped_node, instructions_hashmap, nodes_in_progress)
                        else {
                            continue;
                        };
                        return Some((
                            (mapped_node_coordinates.0 * 2 - third_node_coordinates.0),
                            (mapped_node_coordinates.1 * 2 - third_node_coordinates.1),
                        ));
                    } else if third_node == node {
                        let Some(second_node_coordinates) =
                            find_node(second_node, instructions_hashmap, nodes_in_progress)
                        else {
                            continue;
                        };
                        let Some(mapped_node_coordinates) =
                            find_node(mapped_node, instructions_hashmap, nodes_in_progress)
                        else {
                            continue;
                        };
                        return Some((
                            (mapped_node_coordinates.0 * 2 - second_node_coordinates.0),
                            (mapped_node_coordinates.1 * 2 - second_node_coordinates.1),
                        ));
                    } else {
                        continue;
                    }
                }
            }
        }
    }
    None
}

fn part1(input: &str) -> (i64, i64) {
    let mut instructions_hashmap: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut nodes_in_progress: HashSet<String> = HashSet::new();
    for line in input.lines() {
        interpret_instruction(line, &mut instructions_hashmap);
    }
    find_node("SHOVEL", &instructions_hashmap, &mut nodes_in_progress).unwrap()
}

fn part2(input: &str) -> (i64, i64) {
    let mut instructions_hashmap: HashMap<String, Vec<Instruction>> = HashMap::new();
    let mut nodes_in_progress: HashSet<String> = HashSet::new();
    for line in input.lines() {
        interpret_instruction(line, &mut instructions_hashmap);
    }
    find_node("X", &instructions_hashmap, &mut nodes_in_progress).unwrap()
}

fn main() {
    let input = std::fs::read_to_string("inputs/07.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {:?}", part1(&input));
    // println!("Part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/07-example.txt").unwrap() // replace 00 with the day number
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), (10185, 13797)); // replace 0 with the example's answer
    }
}
