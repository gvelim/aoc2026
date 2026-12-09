use std::{
    fmt::{Debug, Write},
    rc::Rc,
    str::FromStr,
};

fn main() {}

struct Forest {
    width: usize,
    lines: usize,
    map: Rc<[char]>,
}

const Tree: char = '#';
const Ground: char = '.';

impl Forest {
    fn squares_at(self, x: usize, y: usize) -> bool {
        todo!()
    }
    fn index(&self, x: usize, y: usize) -> Option<char> {
        if y >= self.lines || x >= self.width {
            None
        } else {
            Some(self.map[y * self.lines + x])
        }
    }
}

impl Debug for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Forest\n")?;
        f.write_str(&format!("Width:{}, Length:{}", self.width, self.lines))?;
        for (i, c) in self.map.iter().enumerate() {
            if i % self.width == 0 {
                f.write_char('\n')?
            };
            f.write_char(' ')?;
            f.write_char(*c as char)?;
        }
        Ok(())
    }
}

impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Forest {
            width: s.lines().next().map(|s| s.len()).unwrap(),
            lines: s.lines().count(),
            map: s
                .lines()
                .flat_map(|line| line.chars())
                .collect::<Rc<[char]>>(),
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
    fn forest_debug() {
        println!("{:?}", load_forest().expect("forest_debug: Ops!"));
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
