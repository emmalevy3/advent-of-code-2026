use std::{
    collections::{HashMap, HashSet},
};

fn interpret_connection(input_line: &str, connections_hashset: &mut HashSet<(i64, i64)>) {
    let split_line: Vec<&str> = input_line.split("-").collect();
    let connection_start: i64 = split_line[0].parse::<i64>().unwrap();
    if split_line[1].contains(",") {
        let split_connections: Vec<&str> = split_line[1].split(",").collect();
        for connection in split_connections {
            let connection_end = connection.parse::<i64>().unwrap();
            connections_hashset.insert((connection_start, connection_end));
            connections_hashset.insert((connection_end, connection_start));
        }
    } else {
        let connection_end = split_line[1].parse::<i64>().unwrap();
        connections_hashset.insert((connection_start, connection_end));
        connections_hashset.insert((connection_end, connection_start));
    }
}

fn find_corners(connections_count_hashmap: &HashMap<i64, i64>) -> Vec<i64> {
    connections_count_hashmap
        .iter()
        .filter_map(|(key, value)| if *value == 2 { Some(*key) } else { None })
        .collect::<Vec<i64>>()
}

fn find_edges(connections_count_hashmap: &HashMap<i64, i64>) -> Vec<i64> {
    connections_count_hashmap
        .iter()
        .filter_map(|(key, value)| if *value == 3 { Some(*key) } else { None })
        .collect::<Vec<i64>>()
}

fn find_center(connections_count_hashmap: &HashMap<i64, i64>) -> i64 {
    *connections_count_hashmap
        .iter()
        .filter_map(|(key, value)| if *value == 4 { Some(*key) } else { None })
        .collect::<Vec<i64>>()
        .iter()
        .next()
        .unwrap()
}

fn remove_node(node: i64, connections_hashset: &mut HashSet<(i64, i64)>) {
    connections_hashset.retain(|&connection| connection.0 != node && connection.1 != node);
}

fn update_hashmaps(
    connections_hashset: &HashSet<(i64, i64)>,
    connections_hashmap: &mut HashMap<i64, HashSet<i64>>,
    connections_count_hashmap: &mut HashMap<i64, i64>,
) {
    connections_hashmap.clear();
    connections_count_hashmap.clear();
    for connection in connections_hashset {
        let current_connections = connections_hashmap
            .entry(connection.0)
            .or_insert(HashSet::new());
        current_connections.insert(connection.1);
        let current_count = connections_count_hashmap.entry(connection.0).or_insert(0);
        *current_count += 1;
    }
}

fn find_central_square_looper(
    corners: Vec<i64>,
    edges: Vec<i64>,
    connections_hashset: &mut HashSet<(i64, i64)>,
    connections_hashmap: &mut HashMap<i64, HashSet<i64>>,
    mut connections_count_hashmap: &mut HashMap<i64, i64>,
) -> i64 {
    if connections_count_hashmap.len() > 24 {
        for corner in corners {
            remove_node(corner, connections_hashset);
        }
        for edge in edges {
            remove_node(edge, connections_hashset);
        }
        update_hashmaps(
            connections_hashset,
            connections_hashmap,
            &mut connections_count_hashmap,
        );
        find_central_square_looper(
            find_corners(&connections_count_hashmap),
            find_edges(&connections_count_hashmap),
            connections_hashset,
            connections_hashmap,
            connections_count_hashmap,
        )
    } else {
        find_center(&connections_count_hashmap)
    }
}

fn part1(input: &str) -> i64 {
    let mut connections_hashset: HashSet<(i64, i64)> = HashSet::new();
    let mut connections_count_hashmap: HashMap<i64, i64> = HashMap::new();
    let mut connections_hashmap: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in input.lines() {
        interpret_connection(line, &mut connections_hashset);
    }
    update_hashmaps(
        &connections_hashset,
        &mut connections_hashmap,
        &mut connections_count_hashmap,
    );
    let corners = find_corners(&connections_count_hashmap);
    let edges = find_edges(&connections_count_hashmap);
    let part1_answer = find_central_square_looper(
        corners,
        edges,
        &mut connections_hashset,
        &mut connections_hashmap,
        &mut connections_count_hashmap,
    );
    part1_answer
}

fn rotate(square: &Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let mut rotated_square: Vec<Vec<i64>> = vec![Vec::new(); square.len()];
    for row in square {
        for (index, node) in row.iter().enumerate() {
            rotated_square[index].insert(0, *node);
        }
    }
    rotated_square
}

fn mirror(square: &Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let mut mirrored_square: Vec<Vec<i64>> = Vec::new();
    for mut row in square.clone() {
        row.reverse();
        mirrored_square.push(row);
    }
    mirrored_square
}

fn find_position(square: &Vec<Vec<i64>>, node_to_find: i64) -> (i64, i64) {
    for (row_index, row) in square.iter().enumerate() {
        for (column_index, node) in row.iter().enumerate() {
            if *node == node_to_find {
                return (row_index as i64, column_index as i64);
            }
        }
    }
    panic!()
}

fn part2(
    input: &str,
    specified_node_one: (i64, (i64, i64)),
    specified_node_two: (i64, (i64, i64)),
    specified_node_three: (i64, (i64, i64)),
    node_to_find: i64,
) -> (i64, i64) {
    let mut connections_hashset: HashSet<(i64, i64)> = HashSet::new();
    let mut connections_count_hashmap: HashMap<i64, i64> = HashMap::new();
    let mut connections_hashmap: HashMap<i64, HashSet<i64>> = HashMap::new();
    let mut positions_hashmap: HashMap<i64, (i64, i64)> = HashMap::new();
    for line in input.lines() {
        interpret_connection(line, &mut connections_hashset);
    }
    update_hashmaps(
        &connections_hashset,
        &mut connections_hashmap,
        &mut connections_count_hashmap,
    );
    let corners = find_corners(&connections_count_hashmap);
    let mut current_node = corners[0];
    let mut prior_node = -1;
    let mut current_position = (0, 0);
    let mut row: Vec<i64> = vec![current_node];
    positions_hashmap.insert(current_node, (0, 0));
    let mut original_square: Vec<Vec<i64>> = Vec::new();
    loop {
        let next_node = connections_hashmap
            .get(&current_node)
            .unwrap()
            .iter()
            .find(|x| **x != prior_node && *connections_count_hashmap.get(*x).unwrap() != 4)
            .unwrap();
        prior_node = current_node;
        current_position.1 += 1;
        current_node = *next_node;
        positions_hashmap.insert(current_node, current_position);
        row.push(current_node);
        if *connections_count_hashmap.get(&current_node).unwrap() == 2 {
            break;
        }
    }
    original_square.push(row);
    let mut row: Vec<i64> = Vec::new();
    let mut current_row = 1;
    loop {
        current_position.0 = current_row;
        current_position.1 = 0;
        for row_above_node in original_square.last().unwrap() {
            if let Some(next_node) = connections_hashmap
                .get(row_above_node)
                .unwrap()
                .iter()
                .find(|x| !positions_hashmap.contains_key(*x))
            {
                current_node = *next_node;
                positions_hashmap.insert(current_node, current_position);
                row.push(current_node);
                current_position.1 += 1;
            }
        }
        if row.is_empty() {
            break;
        }
        original_square.push(row.drain(0..).collect());
        current_row += 1;
    }
    let mut squares: Vec<Vec<Vec<i64>>> = Vec::new();
    squares.push(rotate(&original_square));
    squares.push(rotate(&rotate(&original_square)));
    squares.push(rotate(&rotate(&rotate(&original_square))));
    squares.push(mirror(&original_square));
    squares.push(mirror(&rotate(&original_square)));
    squares.push(mirror(&rotate(&rotate(&original_square))));
    squares.push(mirror(&rotate(&rotate(&rotate(&original_square)))));
    squares.push(original_square);
    let mut correct_square: Vec<Vec<i64>> = Vec::new();
    let mut correct_offset: (i64, i64) = (0, 0);
    for square in squares {
        let found_one = find_position(&square, specified_node_one.0);
        let offset_one = (
            specified_node_one.1.0 - found_one.0,
            specified_node_one.1.1 - found_one.1,
        );
        let found_two = find_position(&square, specified_node_two.0);
        let offset_two = (
            specified_node_two.1.0 - found_two.0,
            specified_node_two.1.1 - found_two.1,
        );
        let found_three = find_position(&square, specified_node_three.0);
        let offset_three = (
            specified_node_three.1.0 - found_three.0,
            specified_node_three.1.1 - found_three.1,
        );
        if offset_one == offset_two && offset_one == offset_three {
            correct_square = square;
            correct_offset = offset_one;
            break;
        }
    }
    let position_no_offset = find_position(&correct_square, node_to_find);
    (
        position_no_offset.0 + correct_offset.0,
        position_no_offset.1 + correct_offset.1,
    )
}

fn main() {
    let input = std::fs::read_to_string("inputs/06.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!(
        "Part 2: {:?}",
        part2(&input, (1, (47, 30)), (2, (29, 59)), (3, (56, 35)), 2026)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/06-example.txt").unwrap() // replace 00 with the day number
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 6); // replace 0 with the example's answer
    }
}
