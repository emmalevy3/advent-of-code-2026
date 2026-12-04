use itertools::Itertools;
fn part1(input: &str) -> usize {
    const LETTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut instruction_count = 0;
    for line in input.lines() {
        let mut pattern: String = String::new();
        'outer: for x in 1..=(line.len()) {
            let perms = std::iter::repeat_n(LETTERS.iter(), x)
                .multi_cartesian_product()
                .map(|v| v.into_iter().join(""));
            for permutation in perms {
                if instruction_checker(permutation.as_str(), line) {
                    pattern = permutation.clone();
                    break 'outer;
                }
            }
        }
        instruction_count += pattern.len();
    }
    instruction_count
}

fn instruction_checker(pattern: &str, barcode: &str) -> bool {
    for (index, barcode_char) in barcode.chars().enumerate() {
        let pattern_char_index = if index >= pattern.len() {
            index % &pattern.len()
        } else {
            index
        };
        if barcode_char == '?' || Some(barcode_char) == pattern.chars().nth(pattern_char_index) {
            continue;
        } else {
            return false;
        }
    }
    true
}

fn instruction_checker_soft(pattern: &str, barcode: &str) -> bool {
    for (index, barcode_char) in barcode.chars().enumerate() {
        let pattern_char_index = if index >= pattern.len() {
            index % &pattern.len()
        } else {
            index
        };
        if barcode_char == '?'
            || pattern.chars().nth(pattern_char_index) == Some('?')
            || Some(barcode_char) == pattern.chars().nth(pattern_char_index)
        {
            continue;
        } else {
            return false;
        }
    }
    true
}

fn part2(input: &str) -> usize {
    let mut real_input: String = String::new();
    for line in input.lines() {
        real_input.push_str(line);
    }
    for x in 2..=(real_input.len()) {
        if instruction_checker_soft(
            &real_input[..real_input
                .char_indices()
                .nth(x)
                .map_or(real_input.len(), |(idx, _)| idx)],
            &real_input,
        ) {
            return x;
        }
    }
    panic!()
}

fn main() {
    let input = std::fs::read_to_string("inputs/04.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/04-example.txt").unwrap() // replace 00 with the day number
    }
    #[test]
    fn test_function() {
        assert_eq!(instruction_checker_soft("?ro", "rro??"), true);
    }
    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 31); // replace 0 with the example's answer
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), 16); // replace 0 with the example's answer
    }
}
