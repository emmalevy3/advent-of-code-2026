fn find_password(seed: &str, start_index: usize, length: usize) -> String {
    let mut full_string = seed.to_string();
    for x in 1.. {
        let added_string: String = full_string[x - 1..x + x - 1].chars().rev().collect();
        full_string = format!("{full_string}{added_string}");
        if full_string.len() > start_index + length {
            return full_string[start_index - 1..start_index + length - 1].to_string();
        }
    }
    todo!()
}

fn find_password_second(seed: &str, start_index: usize, length: usize) -> String {
    let mut current_length = seed.len();
    if start_index + length < 100 {
        return find_password(seed, start_index, length);
    }
    for x in 1.. {
        current_length += x;
        if current_length >= start_index + length - 1 {
            let last_letter = start_index + length - 1;
            let chunk_start = (current_length - x) + 1;
            if start_index < chunk_start {
                let first_part = find_password_second(seed, start_index, chunk_start - start_index);
                let second_part =
                    find_password_second(seed, chunk_start, last_letter - chunk_start + 1);
                let full_string = format!("{first_part}{second_part}");
                return full_string;
            }
            let offset = last_letter - chunk_start;
            let source_end = x + x - 1;
            let source_start = source_end - offset;
            return find_password_second(seed, source_start, length)
                .chars()
                .rev()
                .collect();
        }
    }
    todo!()
}

fn part1(input: &str) -> String {
    let mut input_lines = input.lines();
    let seed = input_lines.next().unwrap().split(": ").last().unwrap();
    let start_index = input_lines
        .next()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input_lines
        .next()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    find_password(seed, start_index, length)
}

fn part2(input: &str) -> String {
    let mut input_lines = input.lines();
    let seed = input_lines.next().unwrap().split(": ").last().unwrap();
    let start_index = input_lines
        .next()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap()
        + 100000000000000;
    let length = input_lines
        .next()
        .unwrap()
        .split(": ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    find_password_second(seed, start_index, length)
}

fn main() {
    let input = std::fs::read_to_string("inputs/08.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/08-example.txt").unwrap() // replace 00 with the day number
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), "dceacbed"); // replace 0 with the example's answer
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), "edebcaac"); // replace 0 with the example's answer
    }
}
