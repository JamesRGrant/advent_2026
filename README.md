# Advent of Code 2026
Solutions in Rust.

See [www.adventofcode.com](https://www.adventofcode.com)

## Input
There are two files for each day.  One contains test data, one contains the user's data.

## Code Structure
`main.rs` loops through the days, parses the data for a day into an array, and passes it to a day solver module, which then does each problem.
Each day is in an individual module.
There is a python script to generate a new module each day

## Linting
`main.rs` is configured to use the strictest Clippy linting settings.

## Testing
`cargo test --release` will run the following tests:
* test data for each problem (2 per day)
* user data for each problem

The correct answers are set in an array in the `[test]` section of each module

## Run
`cargo run --release`

## Performance optimizations
I enjoy making my code as fast as possible without resorting to unreadable code.

These times are running arch linux (EndeavourOS) on an Intel i9 with 16 GB RAM:
```
01: load/parse      in 143.369µs
 1:        41573070 in  47.000ns
 2:       171338496 in  34.000ns
02: load/parse      in   4.017µs
 1:            3963 in   6.091µs
 2:            6427 in   5.801µs
03: load/parse      in  31.774µs
 1:             415 in 155.128µs
 2:            2553 in   7.534ms
Total elapsed time:      7.927ms
```

Three problmems are unfinished.