use std::collections::HashMap;
use std::cmp::Reverse;

fn part1(input: &str) -> u64 {
    let mut part1_answer = 1;
    part1_answer
}

fn part2(input: &str) -> u64 {
    let mut part2_answer = 1;
    part2_answer
}

fn main() {
    let input = std::fs::read_to_string("inputs/02.txt")
        .expect("Input missing: get the input file");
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
        assert_eq!(part2(&example()), 0); 
    }
}