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
01: load/parse      in 125.698µs
 1:        41573070 in  33.000ns
 2:       171338496 in  41.000ns
02: load/parse      in   3.995µs
 1:            3963 in   6.039µs
 2:            6427 in   6.572µs
Total elapsed time:    171.277µs
```

Three problmems are unfinished.