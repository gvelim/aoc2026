use std::{
    collections::{BinaryHeap, HashMap},
    num::ParseIntError,
};

#[derive(Debug, PartialEq)]
struct Pair {
    val: u8,
    key: u8,
}

impl PartialOrd for Pair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.val.partial_cmp(&other.val) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.key.partial_cmp(&other.key)
    }
}

fn main() -> Result<(), ParseIntError> {
    let values =
        std::fs::read_to_string("src/bin/day1/sample.txt").expect("Ops: File cannot be found");

    let array = values.lines().map(|x| u8::from_str_radix(x, 10)).fold(
        HashMap::<u8, u8>::new(),
        |mut a, b| {
            let val = b.expect("msg");
            let _ = a.entry(val).and_modify(|x| *x += 1).or_default();
            a
        },
    );

    Ok(())
}
