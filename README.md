# Advent of Code 2026 (Rust)

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust as part of learning the language.

## Structure

- `src/bin/dayNN.rs`: one binary per day, each with a `part1` and `part2` function
- `src/bin/daytemplate.rs`: the starting template I copy for each new day
- Each day includes unit tests that check both parts against the puzzle's example input

## Running a day

Puzzle inputs aren't included, as Advent of Code asks people not to share them. To run a day, save your own input as `inputs/NN.txt` (for example `inputs/05.txt`), then:

```bash
cargo run --bin day05
```

To run a day's tests, save the puzzle's example input as `inputs/NN-example.txt`, then:

```bash
cargo test --bin day05
```

## Dependencies

- [itertools](https://crates.io/crates/itertools)