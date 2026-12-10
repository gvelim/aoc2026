use std::{
    collections::HashSet, fmt::{Debug, Write}, str::FromStr, usize,
};

fn main() {
    
    
}

struct Forest {
    width: usize,
    lines: usize,
    map: HashSet<(usize,usize)>
}

const TREE: char = '#';
const GROUND: char = '.';

impl Forest {
    fn square_at(&self, x: usize, y: usize, size:usize) -> bool {
        self.map.get(&(x,y)).is_some() &&
            self.map.get(&(x+size,y)).is_some() &&
            self.map.get(&(x,y+size)).is_some() &&
            self.map.get(&(x+size,y+size)).is_some()
    }
}

impl Debug for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Forest\n")?;
        f.write_str(&format!("Width:{}, Length:{}\n", self.width, self.lines))?;
        (0..self.lines).for_each(|y| {
            (0..self.width).for_each(|x| {
                    self.map
                        .get(&(x,y))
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
        let width =  s.lines().next().map(|s| s.len()).unwrap();
        let lines = s.lines().count();
        Ok(Forest {
            width, lines,
            map: s
                .lines()
                .flat_map(|l| l.chars())
                .enumerate()
                .filter_map(|(idx, char)|
                    TREE.eq(&char).then(|| ( idx - (idx/width) * width, idx / width))
                )
                .collect::<HashSet<(usize,usize)>>(),
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn load_forest() -> Result<Forest, ()> {
        let s = std::fs::read_to_string("src/bin/day3/sample.1.txt").expect("Ops!");
        Forest::from_str(&s)
    }

    #[test]
    fn forest_square_at() {
        let f = load_forest().expect("forest_debug: Ops!");

        assert_eq!(f.square_at(1, 1, 1), false);
        assert_eq!(f.square_at(1, 1, 2), false);
        assert_eq!(f.square_at(1, 1, 3), true);
        assert_eq!(f.square_at(1, 1, 4), false)
    }

    #[test]
    fn forest_debug() {
        println!("{:?}", load_forest().expect("forest_debug: Ops!"));
    }

    #[test]
    fn forest_squares_at() {
        let f = load_forest().expect("forest_index: Ops!");

        assert_eq!(f.squares_at(0, 1), Some(1));
        assert_eq!(f.squares_at(0, 2), Some(1));
        assert_eq!(f.squares_at(0, 3), Some(0));
        assert_eq!(f.squares_at(0, 4), Some(2));
    }

    #[test]
    fn forest_index() {
        let f = load_forest().expect("forest_index: Ops!");

        // #.###
        // .##.#
        // ##.##
        // .#.#.
        // .##.#

        assert_eq!(f.index(0, 0), Some('#'));
        assert_eq!(f.index(4, 4), Some('#'));
        assert_eq!(f.index(0, 4), Some('.'));
        assert_eq!(f.index(0, 2), Some('#'));
        assert_eq!(f.index(4, 0), Some('#'));
        assert_eq!(f.index(5, 0), None);
        assert_eq!(f.index(0, 5), None);
        assert_eq!(f.index(5, 5), None);
    }
}
