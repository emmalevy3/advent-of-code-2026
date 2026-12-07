use core::panic;
use std::collections::HashMap;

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
    instructions_hashmap: &mut HashMap<String, Instruction>,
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
            instructions_hashmap.insert(node.to_string(), at);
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
            instructions_hashmap.insert(node.to_string(), from);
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
            instructions_hashmap.insert(node.to_string(), between);
        }
        _ => panic!(),
    }
}

fn find_node(node: &str, instructions_hashmap: &HashMap<String, Instruction>) -> (i64, i64) {
    let instruction = instructions_hashmap
        .get(node)
        .unwrap_or_else(|| panic!("could not find node '{node}'"));
    match instruction {
        Instruction::At {
            first_coordinate,
            second_coordinate,
        } => (*first_coordinate, *second_coordinate),
        Instruction::From {
            second_node,
            change_one,
            change_two,
        } => {
            let second_node_coordinates = find_node(second_node, &instructions_hashmap);
            (
                (second_node_coordinates.0 + change_one),
                (second_node_coordinates.1 + change_two),
            )
        }
        Instruction::Between {
            second_node,
            third_node,
        } => {
            let second_node_coordinates = find_node(second_node, &instructions_hashmap);
            let third_node_coordinates = find_node(third_node, &instructions_hashmap);
            (
                ((second_node_coordinates.0 + third_node_coordinates.0) / 2),
                ((second_node_coordinates.1 + third_node_coordinates.1) / 2),
            )
        }
    }
}

fn part1(input: &str) -> (i64, i64) {
    let mut instructions_hashmap: HashMap<String, Instruction> = HashMap::new();
    for line in input.lines() {
        interpret_instruction(line, &mut instructions_hashmap);
    }
    find_node("SHOVEL", &instructions_hashmap)
}

fn part2(input: &str) -> u64 {
    let part2_answer = 1;
    part2_answer
}

fn main() {
    let input = std::fs::read_to_string("inputs/07.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {}", part2(&input));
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
