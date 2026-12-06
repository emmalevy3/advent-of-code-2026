use std::collections::HashSet;

fn append(current_value: i64, button_number: i64) -> i64 {
    if current_value == 0 {
        button_number
    } else {
        (current_value.to_string() + &button_number.to_string())
            .parse::<i64>()
            .unwrap()
    }
}

fn multiply(current_value: i64, button_number: i64) -> i64 {
    current_value * button_number
}

fn divide(current_value: i64, button_number: i64) -> i64 {
    current_value / button_number
}

fn replace(current_value: i64, button_number_a: i64, button_number_b: i64) -> i64 {
    (current_value
        .to_string()
        .replace(&button_number_a.to_string(), &button_number_b.to_string()))
    .parse::<i64>()
    .unwrap()
}

fn octate(current_value: i64) -> i64 {
    format!("{:o}", current_value).parse::<i64>().unwrap()
}

fn backspace(current_value: i64) -> i64 {
    if current_value >= -9 && current_value <= 9 {
        0
    } else {
        let mut current_value = current_value.to_string();
        current_value.truncate(current_value.to_string().len() - 1);
        current_value.parse::<i64>().unwrap()
    }
}

fn button_press(current_value: i64, button_label: &str) -> i64 {
    match button_label {
        button if button.starts_with("[*") => multiply(
            current_value,
            button_label
                .strip_prefix("[*")
                .unwrap()
                .strip_suffix("]")
                .unwrap()
                .parse::<i64>()
                .unwrap(),
        ),
        button if button.starts_with("[/") => divide(
            current_value,
            button_label
                .strip_prefix("[/")
                .unwrap()
                .strip_suffix("]")
                .unwrap()
                .parse::<i64>()
                .unwrap(),
        ),
        button if button.contains("->") => {
            let split: Vec<&str> = button_label.split("->").collect();
            let button_number_a = split[0].strip_prefix("[").unwrap().parse::<i64>().unwrap();
            let button_number_b = split[1].strip_suffix("]").unwrap().parse::<i64>().unwrap();
            replace(current_value, button_number_a, button_number_b)
        }
        "[oct]" => octate(current_value),
        "[bksp]" => backspace(current_value),
        button if button.starts_with("[") => append(
            current_value,
            button_label
                .strip_prefix("[")
                .unwrap()
                .strip_suffix("]")
                .unwrap()
                .parse::<i64>()
                .unwrap(),
        ),
        _ => panic!(),
    }
}

fn four_digit_button_press(current_value: i64, button_label: &str) -> i64 {
    if button_press(current_value, button_label) > 9999 {
        current_value
    } else {
        button_press(current_value, button_label)
    }
}

fn looper<'a>(
    current_value: i64,
    button_hashset: &HashSet<&'a str>,
    number_hashset: &mut HashSet<i64>,
) {
    number_hashset.insert(current_value);
    for button in button_hashset {
        let pressed_number = four_digit_button_press(current_value, button);
        if !number_hashset.contains(&pressed_number) {
            looper(pressed_number, button_hashset, number_hashset);
        }
    }
}

fn part1(input: &str) -> i64 {
    let mut button_hashset: HashSet<&str> = HashSet::new();
    for button in input.split(" ").into_iter() {
        button_hashset.insert(button);
    }
    let mut number_hashset: HashSet<i64> = HashSet::new();
    for first_button in button_hashset.clone() {
        let mut current_value: i64 = 0;
        current_value = button_press(current_value, first_button);
        number_hashset.insert(current_value);
        for second_button in button_hashset.clone() {
            let mut current_value: i64 = 0;
            current_value = button_press(current_value, first_button);
            current_value = button_press(current_value, second_button);
            number_hashset.insert(current_value);
            for third_button in button_hashset.clone() {
                let mut current_value: i64 = 0;
                current_value = button_press(current_value, first_button);
                current_value = button_press(current_value, second_button);
                current_value = button_press(current_value, third_button);
                // dbg!(current_value,first_button,second_button,third_button);
                number_hashset.insert(current_value);
            }
        }
    }
    let number_sum: i64 = number_hashset.iter().sum();
    number_sum
}

fn part2(input: &str) -> i64 {
    let mut button_hashset: HashSet<&str> = HashSet::new();
    for button in input.split(" ").into_iter() {
        button_hashset.insert(button);
    }
    let mut number_hashset: HashSet<i64> = HashSet::new();
    looper(0, &button_hashset, &mut number_hashset);
    let number_sum: i64 = number_hashset.iter().sum();
    number_sum
}

fn main() {
    let input = std::fs::read_to_string("inputs/05.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        std::fs::read_to_string("inputs/05-example.txt").unwrap() // replace 00 with the day number
    }

    #[test]
    fn test_functions() {
        assert_eq!(append(3, 3), 33);
        assert_eq!(multiply(123, 11), 1353);
        assert_eq!(divide(118, 7), 16);
        assert_eq!(replace(101, 1, 8), 808);
        assert_eq!(octate(123), 173);
        assert_eq!(backspace(26), 2);
    }

    #[test]
    fn test_buttons() {
        assert_eq!(button_press(3, "[3]"), 33);
        assert_eq!(button_press(123, "[*11]"), 1353);
        assert_eq!(button_press(118, "[/7]"), 16);
        assert_eq!(button_press(101, "[1->8]"), 808);
        assert_eq!(button_press(123, "[oct]"), 173);
        assert_eq!(button_press(26, "[bksp]"), 2);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 4268); // replace 0 with the example's answer
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), 35332647); // replace 0 with the example's answer
    }
}
