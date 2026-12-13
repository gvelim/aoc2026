# Day 1: Dusty Shed

[Advent of Code 2026 — Day 1](https://adventofcode.com/2026/day/1)

## Problem Description

The Christmas train needs six different kinds of supplies before it can leave. Every container in the depot is labelled with an integer ID, and the Elves have kept a list of every container's ID (the puzzle input). Unfortunately, the inventory records that mapped IDs to supplies have been lost.

The Elves remember that they used to have *a lot* of apparatuses, gizmos, and contraptions, so they suspect that the **three most frequently occurring IDs** identify those three supply types. Multiplying those IDs together gives a compact signature for the group.

### Sample Input

```
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
```

### Part One

The three most common IDs in the sample are `76`, `57`, and `43`:

```
76 * 57 * 43 = 186276
```

### Part Two

Part Two applies the same reasoning to the other end of the distribution: the **three least frequently occurring IDs** identify the rarest supplies. For the sample, those IDs are `55`, `45`, and `78`:

```
55 * 45 * 78 = 193050
```

## Solution Design

### Step 1: Parse the IDs

Each line is a single decimal integer. The input is read as one string and each line is parsed explicitly in base 10:

```rust
let values =
    std::fs::read_to_string("src/bin/day1/input.txt").expect("Ops: File cannot be found");
```

### Step 2: Build a Frequency Map

A `HashMap<usize, usize>` maps each ID to the number of times it occurs. A `fold` keeps the map as the accumulator:

```rust
let hmap = values.lines().map(|x| usize::from_str_radix(x, 10)).fold(
    HashMap::<usize, usize>::new(),
    |mut a, b| {
        let val = b.expect("msg");
        let _ = a.entry(val).and_modify(|x| *x += 1).or_default();
        a
    },
);
```

For each value, `entry()` gives us a slot in the map. `and_modify()` increments an existing count, while `or_default()` inserts a zero count when the ID is new. This is the standard frequency-counting pattern: one pass, average O(1) per insertion.

### Step 3: Order the Pairs by Frequency

The map is converted into `Pair` values and placed in a `BinaryHeap`:

```rust
#[derive(Debug, Eq, PartialEq)]
struct Pair {
    val: usize,
    frq: usize,
}

impl PartialOrd for Pair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.frq.partial_cmp(&self.frq)
    }
}

impl Ord for Pair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.frq.cmp(&self.frq)
    }
}
```

The comparison is deliberately **reversed**: the ordering treats a *lower* frequency as greater. Because `BinaryHeap` is a max-heap and `into_sorted_vec()` produces an ascending sequence according to `Ord`, the resulting vector is ordered from highest frequency to lowest:

```rust
let vp = BinaryHeap::from_iter(hmap.into_iter().map(Pair::from)).into_sorted_vec();
```

### Step 4: Multiply the Two Groups

Once ordered, the first three entries are the most common IDs and the last three are the least common:

```rust
println!(
    "Top three = {:?}\nLast three = {:?}",
    vp[..3].iter().map(|x| x.val).product::<usize>(),
    vp[vp.len() - 3..].iter().map(|x| x.val).product::<usize>()
);
```

### A Note on Tie-Breaking

`Pair` derives `Eq`, which compares both `val` and `frq`, but `Ord` compares only `frq`. When two different IDs have the same frequency, `cmp` returns `Equal` even though the values are not equal, which violates the `Ord`/`Eq` consistency contract. The provided input has a clear top three and bottom three, so the answer is unaffected here. A more robust implementation breaks ties explicitly, for example:

```rust
impl Ord for Pair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .frq
            .cmp(&self.frq)
            .then_with(|| other.val.cmp(&self.val))
    }
}
```

## Complexity

With `n` input lines and `k` distinct IDs:

- Time: O(n + k log k) — one pass to count, then sorting the distinct IDs.
- Space: O(k) for the frequency map and ordered pairs.

## Running the Solution

```
cargo run --bin day1
```

Output for the provided input:

```
Top three = 108962172
Last three = 7919340
```

## Key Takeaways

1. **Frequency maps** turn "how often does this appear?" questions into O(1) average-time updates.
2. **Custom `Ord` implementations** let standard collections such as `BinaryHeap` solve non-standard ordering problems.
3. **Iterator adapters** (`fold`, `map`, `product`) keep the data transformation pipeline compact.
4. **Ordering contracts matter**: if two values compare equal, they should also be equal under `Eq`; tie-breaking by the remaining fields restores consistency.
