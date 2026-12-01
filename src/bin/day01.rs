use std::collections::HashMap;
use std::cmp::Reverse;

fn part1(input: &str) -> u64 {
    let id_array: Vec<u64> = input
    .lines()
    .map(|x| x.parse::<u64>().unwrap())
    .collect();
    let mut id_hashmap = HashMap::<u64, u64>::new();
    for id in id_array {
        let current_count = id_hashmap.entry(id).or_insert(0);
        *current_count += 1;
        //if id_hashmap.contains_key(&id) {
        //    let current_count = id_hashmap.entry(id).or_insert(0);
        //    *current_count += 1;
        //} else {
        //    id_hashmap.insert(id, 1);
        //}
    }
    let mut id_vec = id_hashmap.into_iter().collect::<Vec<(u64, u64)>>();
    id_vec.sort_by_key(|count| Reverse(count.1));
    id_vec.truncate(3);

    let mut part1_answer = 1;
    for (x, _y) in id_vec {
        part1_answer *= x;
    }
    part1_answer
}

fn part2(input: &str) -> u64 {
    let id_array: Vec<u64> = input
    .lines()
    .map(|x| x.parse::<u64>().unwrap())
    .collect();
    let mut id_hashmap = HashMap::<u64, u64>::new();
    for id in id_array {
        let current_count = id_hashmap.entry(id).or_insert(0);
        *current_count += 1;
        //if id_hashmap.contains_key(&id) {
        //    let current_count = id_hashmap.entry(id).or_insert(0);
        //    *current_count += 1;
        //} else {
        //    id_hashmap.insert(id, 1);
        //}
    }
    let mut id_vec = id_hashmap.into_iter().collect::<Vec<(u64, u64)>>();
    id_vec.sort_by_key(|count| count.1);
    id_vec.truncate(3);

    let mut part2_answer = 1;
    for (x, _y) in id_vec {
        part2_answer *= x;
    }
    part2_answer
}

fn main() {
    let input = std::fs::read_to_string("inputs/01.txt")
        .expect("Input missing: run .\\scripts\\fetch.ps1 1");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/01-example.txt").unwrap()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 186276); // replace 0 with the example's answer
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), 193050); // replace 0 with the example's answer
    }
}