use std::{
    collections::HashSet,
    fmt::{Debug, Write},
    str::FromStr,
};

fn main() {
    let input = std::fs::read_to_string("src/bin/day3/input.txt").expect("Ops!");
    let f: Forest = Forest::from_str(&input).expect("Ops!");

    println!("Squares: {} ", f.total_squares());
    println!("Squares: {} ", f.total_squares_with_rotation());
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
    fn form_square(&self, side: isize, offset: isize) -> impl Iterator<Item = Option<Tree>> {
        [
            self.displace(0, 0),
            self.displace(side, offset),
            self.displace(-offset, side),
            self.displace(side - offset, side + offset),
        ]
        .into_iter()
    }
    fn square_agaisnt_tree(&self, t: &Tree) -> impl Iterator<Item = Option<Tree>> {
        self.form_square((t.0 - self.0) as isize, (t.1 - self.1) as isize)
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
    fn total_squares(&self) -> usize {
        self.map
            .iter()
            .filter_map(|&t| self.within_bounds(t).then_some(self.squares_count(t)))
            .sum()
    }

    fn total_squares_with_rotation(&self) -> usize {
        self.map
            .iter()
            .map(|t1| {
                self.map
                    .iter()
                    .filter(|t2| t2.0 > t1.0 && t2.1 >= t1.1)
                    .filter_map(|t2| {
                        t1.square_agaisnt_tree(t2)
                            .into_iter()
                            .all(|t| t.and_then(|t| self.map.get(&t)).is_some())
                            .then(|| Some(()))
                    })
                    .count()
            })
            .sum::<usize>()
    }

    fn within_bounds(&self, t: Tree) -> bool {
        t.1 + 1 < self.lines || t.0 + 1 < self.width
    }

    fn squares_count(&self, t: Tree) -> usize {
        (t.0 + 1..self.width)
            .filter(|&s| self.square_at(t, s - t.0, 0))
            .count()
    }

    fn square_at(&self, t: Tree, size: usize, rot: usize) -> bool {
        t.form_square(size as isize, rot as isize)
            .into_iter()
            .all(|t| t.and_then(|t| self.map.get(&t)).is_some())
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
        t1.form_square(2, 1).into_iter().all(|t| {
            t.and_then(|t| {
                println!("{:?} = {:?}", t, f.map.get(&t));
                Some(())
            });
            true
        });
        t1.square_agaisnt_tree(&t2).into_iter().all(|t| {
            t.and_then(|t| {
                println!("{:?} = {:?}", t, f.map.get(&t));
                Some(())
            });
            true
        });
        println!("{:?}", f.total_squares_with_rotation());
    }

    #[test]
    fn forest_total_squares() {
        let s = std::fs::read_to_string("src/bin/day3/sample.3.txt").expect("Ops!");
        let f = Forest::from_str(&s).expect("forest_total_squares: puff!");

        assert_eq!(f.total_squares(), 30)
    }

    #[test]
    fn forest_squares_at() {
        let f = load_forest().expect("forest_debug: Ops!");

        assert_eq!(f.squares_count(Tree(1, 1)), 0);
        assert_eq!(f.squares_count(Tree(4, 4)), 0);
        assert_eq!(f.squares_count(Tree(2, 2)), 1);
        assert_eq!(f.squares_count(Tree(0, 0)), 2);
        assert_eq!(f.squares_count(Tree(4, 0)), 0);
    }

    #[test]
    fn forest_square_at() {
        let f = load_forest().expect("forest_debug: Ops!");
        let t = Tree(0, 0);

        assert_eq!(f.square_at(t, 1, 0), false);
        assert_eq!(f.square_at(t, 2, 0), true);
        assert_eq!(f.square_at(t, 3, 0), false);
        assert_eq!(f.square_at(t, 4, 0), true)
    }

    #[test]
    fn forest_debug() {
        println!("{:?}", load_forest().expect("forest_debug: Ops!"));
    }
}
