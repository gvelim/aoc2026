# Advent of Code 2026 Solutions

This repository contains my solutions to the Advent of Code 2026 challenges, implemented in Rust. Each day presents a unique algorithmic problem that explores different programming concepts and data structures.

## About Advent of Code

[Advent of Code](https://adventofcode.com/) is an annual programming event created by Eric Wastl. It consists of 25 daily programming puzzles released each December, designed to be solvable with any programming language. The puzzles typically increase in difficulty as the days progress.

## Project Structure

Solutions live in the `src/bin` directory, one folder per day. Shared grid and coordinate helpers live at the crate root.

```
src/
├── lib.rs          # crate root and shared helpers
├── field.rs        # generic two-dimensional grid: Field<T>
├── location.rs     # coordinates, direction vectors, rotations
└── bin/
    ├── day1/
    │   ├── main.rs
    │   ├── README.md
    │   ├── input.txt
    │   └── sample.txt
    ├── day2/
    │   ├── main.rs
    │   ├── README.md
    │   ├── input.txt
    │   └── sample.txt
    └── day3/
        ├── main.rs
        ├── README.md
        ├── input.txt
        └── sample.*.txt
```

Each day folder contains:
- `main.rs` — the solution
- `README.md` — the problem statement and an explanation of the approach
- `input.txt` — the puzzle input
- One or more sample files used while developing and testing

To run a specific day's solution:

```
cargo run --bin dayX
```

where `X` is the day number (1–25).

### Shared Utilities

Some helpers are used across days:

- `Location`, `Direction`, and `DirVector` in `location.rs` — signed relative moves, clockwise/counter-clockwise turns, and distance calculations.
- `Field<T>` in `field.rs` — a bounds-checked 2-D grid with `get`/`peek` access, iteration, width/height queries, and `FromStr` parsers for character and digit grids.
- `id_generator` in `lib.rs` — a small incremental ID generator.

## Puzzles and Key Learning Concepts

### Day 1: [Dusty Shed](./src/bin/day1/README.md)
- Count the IDs in the depot and multiply the three most and three least frequent ones.
- _Key concepts: Frequency maps, custom ordering, `BinaryHeap`, iterator folds, `Ord`/`Eq` consistency_

### Day 2: [Fulminating Farmland](./src/bin/day2/README.md)
- Simulate a robot following a colour-coded program around a circular six-waypoint railway, then reorder the instructions to maximise the total distance travelled.
- _Key concepts: Circular indexing, stateful folds, frequency analysis, trait extension methods, `Rc<str>`_

### Day 3: [Foggy Forest](./src/bin/day3/README.md)
- Count squares in a forest grid whose corners are all trees, covering both grid-aligned and tilted squares.
- _Key concepts: Coordinate geometry, `HashSet` spatial lookups, vector rotation, canonical orientation, iterator filtering_

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) — this project uses the **nightly** toolchain and the 2024 edition. The exact toolchain is pinned in `rust-toolchain.toml`, so `rustup` will select it automatically.
- Optional: [Nix](https://nixos.org/) with flakes, plus `direnv`, for a reproducible development shell.

### Installation

1. Clone this repository

```
git clone https://github.com/gvelim/aoc2026.git
cd aoc2026
```

2. Build the project

```
cargo build
```

3. Run a specific day

```
cargo run --bin day1
```

### Using the Nix dev shell (optional)

```
nix develop
```

or, with `direnv`:

```
direnv allow
```

### Running tests

```
cargo test
```

Unit tests are kept alongside the code they exercise. Note that the shared `field.rs` test currently references `src/bin/day4/sample.txt`, which has not been added yet, so the full suite reports one failure until that sample lands.

## Acknowledgments

- Thanks to [Eric Wastl](http://was.tl/) for creating Advent of Code
- The Rust community for their excellent documentation and support

## License

This project is licensed under the GNU General Public License v3.0 - see the [LICENSE](./LICENSE) file for details.
