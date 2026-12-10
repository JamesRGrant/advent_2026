# Advent of Code 2026
Solutions in Rust.

See [www.adventofcode.com](https://www.adventofcode.com)

## Input
There are three files for each day.  For day 1, these are:
* `01_t1.txt` - Test data for part 1
* `01_t2.txt` - Test data for part 2
* `01.txt` - Unique data for the user.

## Code Structure
`main.rs` loops through the days, parses the data for a day into an array, and passes it to a day solver module, which then does each problem.
Each day is in an individual module.
There is a python script to generate a new module each day

## Linting
`main.rs` is configured to use the strictest Clippy linting settings.  Run Clippy or update your editor to run `clippy` rather than `check` on save.

## Testing
`cargo test --release` will run the following tests:
* test data for each problem (2 per day)
* user data for each problem (2 per day)
* any additional test cases created

The correct answers are set in an array in the `[test]` section of each module

## Run
`cargo run --release`

## Performance optimizations
I enjoy making my code as fast as possible without resorting to unreadable code.

These times are running arch linux (EndeavourOS) on an Intel i9 with 16 GB RAM:
```
01: load/parse      in 153.864µs
 1:        41573070 in  36.000ns
 2:       171338496 in  33.000ns
02: load/parse      in   3.678µs
 1:            3963 in   6.194µs
 2:            6427 in   5.646µs
03: load/parse      in  29.728µs
 1:             415 in 132.738µs
 2:            2553 in   8.320ms
04: load/parse      in 287.812µs
 1:            8064 in 221.462µs
 2:            1640 in   8.964ms
05: load/parse      in  12.168µs
 1:           19034 in   9.819µs
 2:        41401153 in  12.421ms
06: load/parse      in 381.372µs
 1:            1079 in  33.000ns
 2:            3140 in   1.339µs
07: load/parse      in  39.716ms
 1:      1004411358 in   1.635µs
 2:         -100001 in 151.885µs
Total elapsed time:     71.001ms
```
