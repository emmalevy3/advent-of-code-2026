use std::collections::HashSet;
fn part1(input: &str) -> u64 {
    let mut tree_hashset = HashSet::new();
    let mut squares = 0;
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.chars().enumerate() {
            if cell == '#' {
                tree_hashset.insert((row, col));
            }
        }
    }
    for (tree_row, tree_col) in &tree_hashset {
        let mut matching_trees: HashSet<_> = tree_hashset
            .clone()
            .into_iter()
            .filter(|(row, col)| tree_row == row && tree_col < col)
            .collect();
        for (top_right_tree_row, top_right_tree_col) in matching_trees {
            let side_length = top_right_tree_col - tree_col;
            if tree_hashset.contains(&(tree_row + side_length, *tree_col))
                && tree_hashset.contains(&(tree_row + side_length, top_right_tree_col))
            {
                squares += 1
            }
        }
    }
    squares
}

fn part2(input: &str) -> i64 {
    let mut tree_hashset = HashSet::<(i64, i64)>::new();
    let mut squares = 0;
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.chars().enumerate() {
            if cell == '#' {
                tree_hashset.insert((row.try_into().unwrap(), col.try_into().unwrap()));
            }
        }
    }
    for (tree_row, tree_col) in &tree_hashset {
        let mut matching_trees: HashSet<_> = tree_hashset
            .clone()
            .into_iter()
            .filter(|(row, col)| tree_row <= row && tree_col < col)
            .collect();
        for (top_right_tree_row, top_right_tree_col) in matching_trees {
            let row_dif = top_right_tree_row - tree_row;
            let col_dif = top_right_tree_col - tree_col;
            if tree_hashset.contains(&(tree_row + col_dif, tree_col - row_dif))
                && tree_hashset
                    .contains(&(top_right_tree_row + col_dif, top_right_tree_col - row_dif))
            {
                squares += 1
            }
        }
    }
    squares
}

fn main() {
    let input = std::fs::read_to_string("inputs/03.txt") // replace 00 with the day number
        .expect("Input missing: get the input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> String {
        std::fs::read_to_string("inputs/03-example.txt").unwrap() // replace 00 with the day number
    }
    #[test]
    fn test_part1() {
        assert_eq!(part1(&example()), 1); // replace 0 with the example's answer
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(&example()), 1); // replace 0 with the example's answer
    }
}
