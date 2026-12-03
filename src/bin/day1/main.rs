use std::collections::{BinaryHeap, HashMap};

fn main() {
    let values =
        std::fs::read_to_string("src/bin/day1/input.txt").expect("Ops: File cannot be found");

    let hmap = values.lines().map(|x| usize::from_str_radix(x, 10)).fold(
        HashMap::<usize, usize>::new(),
        |mut a, b| {
            let val = b.expect("msg");
            let _ = a.entry(val).and_modify(|x| *x += 1).or_default();
            a
        },
    );

    let vp = BinaryHeap::from_iter(hmap.into_iter().map(Pair::from)).into_sorted_vec();

    println!(
        "Top three = {:?}\nLast three = {:?}",
        vp[..3].iter().map(|x| x.val).product::<usize>(),
        vp[vp.len() - 3..].iter().map(|x| x.val).product::<usize>()
    );
}

#[derive(Debug, Eq, PartialEq)]
struct Pair {
    val: usize,
    frq: usize,
}

impl From<(usize, usize)> for Pair {
    fn from(value: (usize, usize)) -> Self {
        Pair {
            val: value.0,
            frq: value.1,
        }
    }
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
