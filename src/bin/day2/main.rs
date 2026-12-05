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

use std::{char, collections::HashMap, iter::repeat, rc::Rc};

fn main() {
    let pgm: Rc<str> = "ggrrogvobgovroggbvrbgvogbbbgrbrbrbrbgoorggborbvbgggvrrbvovgboggbbororgrbovgbrrorrobrrobvrvrrgrbbbbrggorbrrggggrgobrvrgrggrorggrrgrrggrrrogorrrrrbobrrobrorvrovggvgobbrgrbogbrvrgobbbbrrgovrrbgrvvgvbggrrrrgbvggogorbrvrrobbrrrgvggogrogbboorrbbrbbbrgrrbrgorborrbvrrbrvbrrborbbrrvrrbbobrvbbgbrovrggogrrgbgvoobrbbrgborbgrvvgrrogrvgbobvvbvbgrgrggrobororooorrogrbgbobrvorgbroobbovrrrrbvrbbbbgrbrrrrogrgboobbbrrborgbboobgroorgorbrggogorvbbrgggvbrbvvbrbvrbbggbggrrrgorrgrooggbobbbovrgborgrbrobrogbbbbrrovggvbrbrovbbrggvrvbvrbbgrovrgggbbvoooggggggbobboorobrbvgrgroovoobrvgrrorgboorovbobbvobrgrobrrrrbgrgrbrbobbbrrovrvoogbvgrorvggogbrgrgvbvgobggrbgrbogrbobobgrggrrrgborggoobbovrgbobbvororbgggrbgbbbbobobborovbrbbbvgrrgobrorbbrboggvbbgbrbogvogorvrvrgovgrggrrvvgrggbgbborbrborbrbggogrbrgbgbvbbgorrrbovbbgogrgrroborborvgbrrgvggbrbgrgbbrrrroggbvobrbrgobgrrgvggrborrrvrgobrrgobvggvbobgbrrbgoogobgvobbrbovobgorrgbbgbbgrrrvbvbgrovgrrbovovgrrgogrvboroorvrbrbrorbgrrbrrobbovgvrrborrgvbbroorggvoggrgbrbggrgbbvggrgrgrbvoogrgrbrvgbvbovbgborrr".into();

    let measure_distance_from_r = |pgm: Rc<str>, wp: WayPoint| {
        let robot = Robot::load_program(&pgm);
        println!("Total distance travelled: {:?}", robot.total_distance(wp));
    };
    measure_distance_from_r(pgm.clone(), WayPoint::new('r').unwrap());
    measure_distance_from_r(pgm.optimise_programe(), WayPoint::new('r').unwrap());
}

const RAILWAY: &str = "roygbv";

#[derive(Debug)]
struct WayPoint {
    sw: usize, // position within RAILWAY string
}

impl WayPoint {
    fn new(c: char) -> Option<WayPoint> {
        RAILWAY.find(c).and_then(|sw| Some(WayPoint { sw }))
    }

    fn travel(&self, dst: char) -> Option<(usize, WayPoint)> {
        // find position of destination waypoint 'dst'
        RAILWAY.find(dst).and_then(|dw| {
            Some((
                // derive travel distance between the two waypoint indexes
                match self.sw.cmp(&dw) {
                    std::cmp::Ordering::Less => usize::abs_diff(self.sw, dw),
                    // same waypoint distance
                    std::cmp::Ordering::Equal => RAILWAY.len(),
                    // wrap around railway.length()
                    std::cmp::Ordering::Greater => RAILWAY.len() - self.sw + dw,
                },
                // return destination waypoint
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

        // extract waypoint frequencies
        // calculate distance per waypoint frequency from start
        let mut pgm = self.frequencies().into_iter().fold(
            Vec::<((char, usize), usize)>::new(),
            |mut vec, freq| {
                let (dist, _) = start
                    .travel(freq.0)
                    .expect(&format!("Invalid waypoint: {} in '{self}'", freq.0));
                vec.push((freq, dist));
                vec
            },
        );
        // sort waypoints by longer distance travelled
        pgm.sort_by(|a, b| b.1.cmp(&a.1));

        // rewrite program based on order and frequencies
        String::from_iter(
            pgm.into_iter()
                .flat_map(|((chr, frq), _)| repeat(chr).take(frq)),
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
        println!("Program: {:?}", pgm);
        let robot = Robot::load_program(&pgm.optimise_programe());
        assert_eq!(robot.total_distance(WayPoint::new('r').unwrap()), 103usize);
        println!("Optimised{:?}", robot.prg);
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
