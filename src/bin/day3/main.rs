use std::{
    collections::HashSet,
    fmt::{Debug, Write},
    str::FromStr,
};

fn main() {
    let input = std::fs::read_to_string("src/bin/day3/input.txt").expect("Ops!");
    let f: Forest = Forest::from_str(&input).expect("Ops!");
    let orthogonal = |a: &Tree, b: &Tree| b.0 > a.0 && b.1 == a.1;
    let inclined = |a: &Tree, b: &Tree| b.0 > a.0 && b.1 > a.1;

    let part1 = f.total_squares(orthogonal);
    let part2 = f.total_squares(inclined);
    println!("Squares: {} ", part1);
    assert_eq!(part1, 277);
    println!("Squares: {} ", part1 + part2);
    assert_eq!(part1 + part2, 1103);
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Tree(usize, usize);

impl Tree {
    fn displace(&self, x: isize, y: isize) -> Option<Tree> {
        let x = self.0 as isize + x;
        let y = self.1 as isize + y;
        if x.is_negative() || y.is_negative() {
            return None;
        }
        Some(Tree(x as usize, y as usize))
    }
    fn square_corners(&self, t: &Tree) -> impl Iterator<Item = Option<Tree>> {
        let (side, offset) = ((t.0 - self.0) as isize, (t.1 - self.1) as isize);
        [
            self.displace(side - offset, side + offset),
            self.displace(-offset, side),
        ]
        .into_iter()
    }
}

struct Forest {
    width: usize,
    lines: usize,
    map: HashSet<Tree>,
}

const TREE: char = '#';
const GROUND: char = '.';

impl Forest {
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
}

impl Debug for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Forest\n")?;
        f.write_str(&format!("Width:{}, Length:{}\n", self.width, self.lines))?;
        (0..self.lines).for_each(|y| {
            (0..self.width).for_each(|x| {
                self.map
                    .get(&Tree(x, y))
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
                        .then(|| Tree(idx - (idx / width) * width, idx / width))
                })
                .collect::<HashSet<Tree>>(),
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
    fn tree_displace() {
        let t = Tree(0, 0);
        assert_eq!(t.displace(10, 0), Some(Tree(10, 0)));
        assert_eq!(t.displace(0, 10), Some(Tree(0, 10)));
        assert_eq!(t.displace(-1, 10), None);
        assert_eq!(t.displace(10, -1), None);
        assert_eq!(t.displace(10, 10).and_then(|t| t.displace(-11, -11)), None);
    }

    #[test]
    fn tree_squares() {
        let f = Forest::from_str(
            &"..#....\n\
              ....#..\n\
              .#....#\n\
              ...#...\n\
              #....#.\n\
              ..#....\n\
              ....#..",
        )
        .expect("ok");
        let t1 = Tree(1, 2);
        let t2 = Tree(3, 3);
        assert!(
            t1.square_corners(&t2)
                .into_iter()
                .all(|t| t.and_then(|t| f.map.get(&t)).is_some())
        );
        assert_eq!(6, f.total_squares(|a, b| b.0 > a.0 && b.1 > a.1));
    }

    #[test]
    fn forest_total_squares() {
        let s = std::fs::read_to_string("src/bin/day3/sample.3.txt").expect("Ops!");
        let f = Forest::from_str(&s).expect("forest_total_squares: puff!");

        assert_eq!(f.total_squares(|a, b| b.0 > a.0 && b.1 == a.1), 30)
    }

    #[test]
    fn forest_debug() {
        println!("{:?}", load_forest().expect("forest_debug: Ops!"));
    }
}
