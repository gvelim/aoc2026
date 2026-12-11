use std::{
    collections::HashSet,
    fmt::{Debug, Write},
    str::FromStr,
};

fn main() {
    let input = std::fs::read_to_string("src/bin/day3/input.txt").expect("Ops!");
    let f: Forest = Forest::from_str(&input).expect("Ops!");

    println!("Squares: {} ", f.total_squares());
}

struct Forest {
    width: usize,
    lines: usize,
    map: HashSet<(usize, usize)>,
}

const TREE: char = '#';
const GROUND: char = '.';

impl Forest {
    fn total_squares(&self) -> usize {
        self.map
            .iter()
            .filter(|(_, y)| y + 1 < self.lines)
            .filter_map(|(x, y)| {
                let c = (x + 1..self.width)
                    .inspect(|x| print!("\n{:?}", ((x, y), x)))
                    .filter(|s| self.square_at(*x, *y, s - x))
                    .inspect(|_| print!("= found"))
                    .count();
                if c > 0 { Some(c) } else { None }
            })
            .sum()
    }

    fn square_at(&self, x: usize, y: usize, size: usize) -> bool {
        self.map.get(&(x, y)).is_some()
            && self.map.get(&(x + size, y)).is_some()
            && self.map.get(&(x, y + size)).is_some()
            && self.map.get(&(x + size, y + size)).is_some()
    }
}

impl Debug for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Forest\n")?;
        f.write_str(&format!("Width:{}, Length:{}\n", self.width, self.lines))?;
        (0..self.lines).for_each(|y| {
            (0..self.width).for_each(|x| {
                self.map
                    .get(&(x, y))
                    .and_then(|_| f.write_char(TREE).ok())
                    .or_else(|| f.write_char(GROUND).ok());
            });
            f.write_str("\n").ok();
        });
        Ok(())
    }
}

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
                        .then(|| (idx - (idx / width) * width, idx / width))
                })
                .collect::<HashSet<(usize, usize)>>(),
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn load_forest() -> Result<Forest, ()> {
        let s = std::fs::read_to_string("src/bin/day3/sample.2.txt").expect("Ops!");
        Forest::from_str(&s)
    }

    #[test]
    fn forest_total_squares() {
        let s = std::fs::read_to_string("src/bin/day3/sample.3.txt").expect("Ops!");
        let f = Forest::from_str(&s).expect("forest_total_squares: puff!");

        assert_eq!(f.total_squares(), 30)
    }

    #[test]
    fn forest_square_at() {
        let f = load_forest().expect("forest_debug: Ops!");

        assert_eq!(f.square_at(0, 0, 1), false);
        assert_eq!(f.square_at(0, 0, 2), true);
        assert_eq!(f.square_at(0, 0, 3), false);
        assert_eq!(f.square_at(0, 0, 4), true)
    }

    #[test]
    fn forest_debug() {
        println!("{:?}", load_forest().expect("forest_debug: Ops!"));
    }
}
