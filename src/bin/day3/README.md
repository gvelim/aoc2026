# Day 3: Foggy Forest

[Advent of Code 2026 — Day 3](https://adventofcode.com/2026/day/3)

## Problem Description

The Elves hand you a map of a forest. Each position in the grid is either a tree (`#`) or ground (`.`). The task is to count how many times four trees appear at the four corners of a square.

### Part One: Grid-Aligned Squares

Only squares whose sides follow the grid count. For example, this map contains one square:

```
#...#
.....
.....
.....
#...#
```

A 5×5 map filled entirely with trees contains `30` axis-aligned squares: sixteen 1×1, nine 2×2, four 3×3, and one 4×4.

### Part Two: Tilted Squares

The forest can also contain squares that are **rotated** relative to the grid. Part Two extends the count to every square whose four corners are trees, regardless of orientation.

The repository's `sample.4.txt` is a tilted-square test map:

```
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
```

It contains `6` tilted squares and no grid-aligned ones. As a larger sanity check, the all-tree 5×5 map contains `30` axis-aligned squares and `20` tilted squares, for `50` total.

The final answer is the total number of squares: grid-aligned plus tilted.

## Solution Design

### Representing the Forest

Only tree positions matter, so the grid is stored as a set of coordinates:

```rust
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Tree(usize, usize);

struct Forest {
    width: usize,
    lines: usize,
    map: HashSet<Tree>,
}
```

A `HashSet<Tree>` gives average O(1) membership tests for corner checks, which is the operation that dominates the algorithm.

### Parsing the Map

Each character is visited once. Trees are kept; ground is discarded. The linear character index is converted back into `(x, y)` coordinates:

```rust
impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().next().map(|s| s.len()).unwrap();
        let lines = s.lines().count();
        Ok(Forest {
            width,
            lines,
            map: s
                .lines()
                .flat_map(|l| l.chars())
                .enumerate()
                .filter_map(|(idx, char)| {
                    TREE.eq(&char)
                        .then(|| Tree(idx - (idx / width) * width, idx / width))
                })
                .collect::<HashSet<Tree>>(),
        })
    }
}
```

`idx % width` gives the column and `idx / width` gives the row; the subtraction form is used to avoid a second division.

### Safe Coordinate Offsets

`Tree::displace()` applies a signed offset and rejects positions that would become negative:

```rust
impl Tree {
    fn displace(&self, x: isize, y: isize) -> Option<Tree> {
        let x = self.0 as isize + x;
        let y = self.1 as isize + y;
        if x.is_negative() || y.is_negative() {
            return None;
        }
        Some(Tree(x as usize, y as usize))
    }
}
```

Returning `Option<Tree>` keeps out-of-bounds calculations explicit and composable.

### Deriving the Other Two Corners

Given two adjacent corners `a` and `b`, let the side vector be:

```
s = b - a = (dx, dy)
```

Rotating `s` by 90° counter-clockwise gives another side vector:

```
r = (-dy, dx)
```

The remaining two corners are therefore `a + r` and `b + r`. In the code, `side = dx` and `offset = dy`:

```rust
fn square_corners(&self, t: &Tree) -> impl Iterator<Item = Option<Tree>> {
    let (side, offset) = ((t.0 - self.0) as isize, (t.1 - self.1) as isize);
    [
        self.displace(side - offset, side + offset),
        self.displace(-offset, side),
    ]
    .into_iter()
}
```

The first expression is `a + s + r`; the second is `a + r`. The same formula works for axis-aligned and tilted squares:

- If `s = (dx, 0)`, then `r = (0, dx)` and the square is grid-aligned.
- If both `dx` and `dy` are positive, then the square is tilted.

Because screen coordinates grow downwards, positive `y` means "down the map".

### Counting Squares

`total_squares()` accepts a predicate that chooses which directed edge represents a square:

```rust
fn total_squares(&self, cmp: impl Fn(&Tree, &Tree) -> bool) -> usize {
    self.map
        .iter()
        .map(|t1| {
            self.map
                .iter()
                .filter(|t2| cmp(t1, t2))
                .filter(|t2| {
                    t1.square_corners(t2)
                        .into_iter()
                        .all(|t| t.and_then(|t| self.map.get(&t)).is_some())
                })
                .count()
        })
        .sum::<usize>()
}
```

For every ordered pair `(t1, t2)` accepted by the predicate, the two computed corners are looked up in the `HashSet`. If both exist, the pair contributes one square.

The two predicates select a **canonical edge** so that each square is counted exactly once:

```rust
let orthogonal = |a: &Tree, b: &Tree| b.0 > a.0 && b.1 == a.1;
let inclined = |a: &Tree, b: &Tree| b.0 > a.0 && b.1 > a.1;
```

- **Grid-aligned squares**: the canonical edge is the top edge, traversed left-to-right (`dy == 0`, `dx > 0`). The construction extends the square downwards, so each aligned square is found once, via its top edge.
- **Tilted squares**: exactly one of the four directed edges of a tilted square has both `dx > 0` and `dy > 0`. Choosing that unique edge as `a -> b` and rotating 90° counter-clockwise points into the square, so the other two corners are found once.

### Running Both Parts

```rust
let part1 = f.total_squares(orthogonal);
let part2 = f.total_squares(inclined);
```

Part One is the count of aligned squares. Part Two is the total count, so the two results are added.

## Complexity

Let `T` be the number of trees:

- Time: O(T²) — every ordered pair is considered, with O(1) hash lookups per candidate.
- Space: O(T) for the coordinate set.

For the provided 141×141 input this is comfortably fast in Rust. If the grid grew much larger, candidates could be narrowed by grouping trees by row or by diagonal before the corner checks.

## Running the Solution

```
cargo run --bin day3
```

Output for the provided input:

```
Squares: 277
Squares: 1103
```

The first value is the Part One answer (`277`). The second value is the total after adding the tilted squares (`826` more).

The unit tests cover parsing, coordinate displacement, the all-tree 5×5 case (`30` aligned squares), and the tilted-square sample (`6` tilted squares):

```
cargo test --bin day3
```

## Key Takeaways

1. **Spatial hashing**: storing only tree coordinates in a `HashSet` avoids scanning the full grid for every corner check.
2. **Vector rotation** is a compact way to derive the remaining corners of a square: rotate the side vector by 90°.
3. **Canonical orientation** prevents double counting. Choosing a unique directed edge per square is the key to a correct total.
4. **Strategy via closures**: the same `total_squares` routine handles both parts by accepting a different edge predicate.
5. **Explicit bounds handling** with `Option` makes coordinate arithmetic safer and easier to compose.
