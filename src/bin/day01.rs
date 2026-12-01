fn part1(input: &str) -> u64 {
    0 // your part 1 solution goes here
}

fn part2(input: &str) -> u64 {
    0 // your part 2 solution goes here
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
}