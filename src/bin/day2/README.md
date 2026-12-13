# Day 2: Fulminating Farmland

[Advent of Code 2026 — Day 2](https://adventofcode.com/2026/day/2)

## Problem Description

A farm robot follows a long program of colourful waypoints, watering, fertilising, and weeding as it travels. The waypoints repeat in a fixed six-colour cycle:

```
r o y g b v
```

The colours are red, orange, yellow, green, blue, and violet. The robot starts at a **red** waypoint, and it always travels **forward** to the next waypoint of the requested colour.

For example, starting at red:

- An instruction `o` moves one position forward to orange.
- An instruction `r` moves a full six positions forward, ending at the next red waypoint.

The robot's program is a string made from the six colour letters (the puzzle input).

### Sample Programs

| Program | Total distance |
| --- | ---: |
| `obbvb` | 16 |
| `roygbv` | 11 |
| `vbgyor` | 30 |
| `vvvvvv` | 35 |

For `obbvb`, the robot travels:

```
r -> o : 1
o -> b : 3
b -> b : 6
b -> v : 1
v -> b : 5
-----------
total  : 16
```

### Part One

Starting at red, compute the total distance travelled by the given program.

### Part Two

The Elves may **reorder the instructions** in the program to make the robot cover as much of the farm as possible. The multiset of instructions is unchanged; only their order changes.

The maximum is obtained by:

1. Grouping identical instructions together — each repeated same-colour jump is a full six-step lap, the largest possible single move.
2. Ordering the groups by **decreasing distance from the starting red waypoint**.

For the program `roygbvroygbvroygbv` (three of each colour), the reordered program is:

```
rrrvvvbbbgggyyyooo
```

which travels `103` instead of the original `23`.

## Solution Design

### The Railway Model

The railway is a constant string:

```rust
const RAILWAY: &str = "roygbv";
```

A `WayPoint` stores only its index inside that string:

```rust
#[derive(Debug)]
struct WayPoint {
    sw: usize, // position within RAILWAY string
}

impl WayPoint {
    fn new(c: WayPointColour) -> Option<WayPoint> {
        RAILWAY.find(c).and_then(|sw| Some(WayPoint { sw }))
    }
}
```

### Computing a Move

`travel()` returns both the distance and the destination waypoint. The distance is the forward distance around the circular railway:

```rust
fn travel(&self, dst: WayPointColour) -> Option<(Distance, WayPoint)> {
    RAILWAY.find(dst).and_then(|dw| {
        Some((
            match self.sw.cmp(&dw) {
                std::cmp::Ordering::Less => usize::abs_diff(self.sw, dw),
                std::cmp::Ordering::Equal => RAILWAY.len(),
                std::cmp::Ordering::Greater => RAILWAY.len() - self.sw + dw,
            },
            WayPoint { sw: dw },
        ))
    })
}
```

The three cases are:

- **Less**: the destination is ahead, so the distance is simply `destination - current`.
- **Equal**: the robot wants the next waypoint of the colour it is already on, which is one full lap of six positions.
- **Greater**: the destination is behind, so the robot wraps around: `6 - current + destination`.

### Simulating the Program

`Robot::total_distance()` folds over the program. The accumulator is `(distance_so_far, current_waypoint)`:

```rust
fn total_distance(&self, start: WayPoint) -> Distance {
    self.prg
        .chars()
        .fold((0, start), |(acc, start), next| {
            let (distance, dest) = start.travel(next).expect(&format!(
                "Invalid Waypoint: {} in program '{}'",
                next, self.prg
            ));
            (acc + distance, dest)
        })
        .0
}
```

This is a small state machine: each instruction updates both the accumulated cost and the state used by the next instruction.

### Reordering the Program (Part Two)

The optimisation is expressed as an extension trait on `Program`:

```rust
trait ProgramOps {
    fn optimise_programe(&self) -> Self;
    fn frequencies(&self) -> HashMap<WayPointColour, Distance>;
}
```

`frequencies()` produces a map from colour to occurrence count. `optimise_programe()` then attaches each colour's distance from the start, sorts by that distance in descending order, and rebuilds the program by repeating each colour according to its frequency:

```rust
fn optimise_programe(&self) -> Program {
    let start = WayPoint::new('r').unwrap();

    let mut pgm = self.frequencies().into_iter().fold(
        Vec::<((WayPointColour, Distance), usize)>::new(),
        |mut vec, freq| {
            let (dist, _) = start
                .travel(freq.0)
                .expect(&format!("Invalid waypoint: {} in '{self}'", freq.0));
            vec.push((freq, dist));
            vec
        },
    );
    pgm.sort_by(|wpa, wpb| wpb.1.cmp(&wpa.1));

    String::from_iter(
        pgm.into_iter()
            .flat_map(|((wpc, frq), _)| repeat(wpc).take(frq)),
    )
    .into()
}
```

Distances from the starting red waypoint are:

| Colour | Index | Distance from `r` |
| --- | ---: | ---: |
| `r` | 0 | 6 |
| `o` | 1 | 1 |
| `y` | 2 | 2 |
| `g` | 3 | 3 |
| `b` | 4 | 4 |
| `v` | 5 | 5 |

Sorting these in descending order gives `r, v, b, g, y, o`. Consecutive groups then follow the railway backwards, so each inter-group jump has length `5`, the longest distance between two *different* colours. If the program does not use every colour — the provided input, for example, contains no `y` instructions — the same rule is applied to the colours that are present; a jump across a missing colour is correspondingly shorter.

### Why `Rc<str>`?

The program type is:

```rust
type Program = Rc<str>;
```

`Rc<str>` gives cheap shared ownership: the program can be passed to `Robot::load_program` and measured both before and after optimisation without copying the string. A `Program` is immutable, so reference counting is sufficient; no locking or mutation is required.

## Complexity

Let `n` be the program length and `k = 6` the number of colours:

- **Part One**: O(n) time and O(1) extra space.
- **Part Two**: O(n + k log k) time and O(k) extra space.

## Running the Solution

```
cargo run --bin day2
```

Output for the provided input:

```
Total distance travelled: 3714
Total distance travelled: 6097
```

The second value is the distance after reordering the instructions.

## Key Takeaways

1. **Circular indexing** reduces waypoint movement to a small `match` on the relative order of two indices.
2. **`fold` as a state machine** models a sequence of instructions without mutable loop variables.
3. **Extension traits** let you add domain operations (`optimise_programe`, `frequencies`) to existing types without changing their definitions.
4. **Frequency analysis** turns an ordering problem into a small grouping and sorting problem.
5. **`Rc<str>`** provides cheap, immutable sharing when the same program is used in several places.
