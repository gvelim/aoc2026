// travel = cur_X[ next ]
//
// PRG: obbvb
// roygbv = 612345 : cur_R[o] = 1 -> cur_O
// vroygb = 612345 : cur_V[b] = 5 -> cur_B
// bvroyg = 612345 : cur_B[b] = 6 -> cur_B[v] = 1 -> cur_V
// gbvroy = 612345 :
// ygbvro = 612345 :
// oygbvr = 612345 : cur_O[b] = 3 -> cur_B
//
// roygbv
// 612345
// 456123
// 012345
//  >2<
//     >5<
// 0<
// >1<
// 6 - abs(2-5) = 3
// 6 - abs(2-0) = 4
// abs(2-1) = 1
// abs(0-1) = 1

use std::{
    char,
    collections::{BinaryHeap, HashMap},
    iter::repeat,
    rc::Rc,
};

fn main() {
    let pgm: Rc<str> = "ggrrogvobgovroggbvrbgvogbbbgrbrbrbrbgoorggborbvbgggvrrbvovgboggbbororgrbovgbrrorrobrrobvrvrrgrbbbbrggorbrrggggrgobrvrgrggrorggrrgrrggrrrogorrrrrbobrrobrorvrovggvgobbrgrbogbrvrgobbbbrrgovrrbgrvvgvbggrrrrgbvggogorbrvrrobbrrrgvggogrogbboorrbbrbbbrgrrbrgorborrbvrrbrvbrrborbbrrvrrbbobrvbbgbrovrggogrrgbgvoobrbbrgborbgrvvgrrogrvgbobvvbvbgrgrggrobororooorrogrbgbobrvorgbroobbovrrrrbvrbbbbgrbrrrrogrgboobbbrrborgbboobgroorgorbrggogorvbbrgggvbrbvvbrbvrbbggbggrrrgorrgrooggbobbbovrgborgrbrobrogbbbbrrovggvbrbrovbbrggvrvbvrbbgrovrgggbbvoooggggggbobboorobrbvgrgroovoobrvgrrorgboorovbobbvobrgrobrrrrbgrgrbrbobbbrrovrvoogbvgrorvggogbrgrgvbvgobggrbgrbogrbobobgrggrrrgborggoobbovrgbobbvororbgggrbgbbbbobobborovbrbbbvgrrgobrorbbrboggvbbgbrbogvogorvrvrgovgrggrrvvgrggbgbborbrborbrbggogrbrgbgbvbbgorrrbovbbgogrgrroborborvgbrrgvggbrbgrgbbrrrroggbvobrbrgobgrrgvggrborrrvrgobrrgobvggvbobgbrrbgoogobgvobbrbovobgorrgbbgbbgrrrvbvbgrovgrrbovovgrrgogrvboroorvrbrbrorbgrrbrrobbovgvrrborrgvbbroorggvoggrgbrbggrgbbvggrgrgrbvoogrgrbrvgbvbovbgborrr".into();

    let measure_distance = |pgm: Rc<str>| {
        let robot = Robot::load_program(&pgm);
        println!(
            "Total distance travelled: {:?}",
            WayPoint::new('r').and_then(|wp| Some(robot.total_distance(wp)))
        );
    };
    measure_distance(pgm.clone());
    measure_distance(pgm.optimise_programe());
}

const RAILWAY: &str = "roygbv";

#[derive(Debug)]
struct WayPoint {
    sw: usize,
}

impl WayPoint {
    fn new(c: char) -> Option<WayPoint> {
        RAILWAY.find(c).and_then(|sw| Some(WayPoint { sw }))
    }
    fn travel(&self, c: char) -> Option<(usize, WayPoint)> {
        RAILWAY.find(c).and_then(|dw| {
            Some((
                match self.sw.cmp(&dw) {
                    std::cmp::Ordering::Less => usize::abs_diff(self.sw, dw),
                    std::cmp::Ordering::Equal => 6,
                    std::cmp::Ordering::Greater => RAILWAY.len() - self.sw + dw,
                },
                WayPoint { sw: dw },
            ))
        })
    }
}

struct Robot {
    prg: Rc<str>,
}

impl Robot {
    fn load_program(prg: &str) -> Robot {
        Robot { prg: prg.into() }
    }

    fn total_distance(&self, start: WayPoint) -> usize {
        self.prg
            .chars()
            .fold((0usize, start), |(acc, start), next| {
                let (distance, dest) = start.travel(next).expect(&format!(
                    "Invalid Waypoint: {} in program '{}'",
                    next, self.prg
                ));
                (acc + distance, dest)
            })
            .0
    }
}

trait ProgramOps {
    fn optimise_programe(&self) -> Self;
    fn frequencies(&self) -> HashMap<char, usize>;
}

impl ProgramOps for Rc<str> {
    fn optimise_programe(&self) -> Rc<str> {
        let start = WayPoint::new('r').unwrap();
        let frq = self.frequencies();

        let mut pgm =
            frq.into_iter()
                .fold(Vec::<(char, usize, usize)>::new(), |mut vec, (chr, frq)| {
                    let (dist, _) = start
                        .travel(chr)
                        .expect(&format!("Invalid waypoint: {chr} in '{self}'"));
                    vec.push((chr, dist, frq));
                    vec
                });
        pgm.sort_by(|a, b| b.1.cmp(&a.1));
        String::from_iter(
            pgm.into_iter()
                .flat_map(|(chr, _, frq)| repeat(chr).take(frq)),
        )
        .into()
    }
    fn frequencies(&self) -> HashMap<char, usize> {
        self.chars().fold(HashMap::new(), |mut map, chr| {
            map.entry(chr).and_modify(|x| *x += 1).or_insert(1usize);
            map
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const PGMS: [(&str, usize); 4] = [
        ("obbvb", 16usize),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    #[test]
    fn sort_program() {
        let pgm: Rc<str> = "roygbvroygbvroygbv".into();
        let robot = Robot::load_program(&pgm.optimise_programe());
        assert_eq!(robot.total_distance(WayPoint::new('r').unwrap()), 103usize);
    }

    #[test]
    fn pgm_tests() {
        for (pgm, out) in PGMS {
            let robot = Robot::load_program(pgm);
            print!("{:?} = ", pgm);
            assert_eq!(robot.total_distance(WayPoint::new('r').unwrap()), out);
            println!("{:?}", out);
        }
    }
}
