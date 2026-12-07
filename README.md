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
01: load/parse      in 130.538µs
 1:        41573070 in  34.000ns
 2:       171338496 in  31.000ns
02: load/parse      in   3.703µs
 1:            3963 in   5.653µs
 2:            6427 in   5.256µs
03: load/parse      in  29.566µs
 1:             415 in 127.210µs
 2:            2553 in   8.073ms
04: load/parse      in 295.470µs
 1:            8064 in 221.984µs
 2:            1640 in   8.636ms
05: load/parse      in  14.599µs
 1:           19034 in   9.893µs
 2:        41401153 in  11.602ms
Total elapsed time:     29.295ms
```

Three problmems are unfinished.