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

use std::char;

fn main() {
    let pgm = "ggrrogvobgovroggbvrbgvogbbbgrbrbrbrbgoorggborbvbgggvrrbvovgboggbbororgrbovgbrrorrobrrobvrvrrgrbbbbrggorbrrggggrgobrvrgrggrorggrrgrrggrrrogorrrrrbobrrobrorvrovggvgobbrgrbogbrvrgobbbbrrgovrrbgrvvgvbggrrrrgbvggogorbrvrrobbrrrgvggogrogbboorrbbrbbbrgrrbrgorborrbvrrbrvbrrborbbrrvrrbbobrvbbgbrovrggogrrgbgvoobrbbrgborbgrvvgrrogrvgbobvvbvbgrgrggrobororooorrogrbgbobrvorgbroobbovrrrrbvrbbbbgrbrrrrogrgboobbbrrborgbboobgroorgorbrggogorvbbrgggvbrbvvbrbvrbbggbggrrrgorrgrooggbobbbovrgborgrbrobrogbbbbrrovggvbrbrovbbrggvrvbvrbbgrovrgggbbvoooggggggbobboorobrbvgrgroovoobrvgrrorgboorovbobbvobrgrobrrrrbgrgrbrbobbbrrovrvoogbvgrorvggogbrgrgvbvgobggrbgrbogrbobobgrggrrrgborggoobbovrgbobbvororbgggrbgbbbbobobborovbrbbbvgrrgobrorbbrboggvbbgbrbogvogorvrvrgovgrggrrvvgrggbgbborbrborbrbggogrbrgbgbvbbgorrrbovbbgogrgrroborborvgbrrgvggbrbgrgbbrrrroggbvobrbrgobgrrgvggrborrrvrgobrrgobvggvbobgbrrbgoogobgvobbrbovobgorrgbbgbbgrrrvbvbgrovgrrbovovgrrgogrvboroorvrbrbrorbgrrbrrobbovgvrrborrgvbbroorggvoggrgbrbggrgbbvggrgrgrbvoogrgrbrvgbvbovbgborrr";

    println!(
        "Total distance travelled: {:?}",
        WayPoint::new('r').and_then(|wp| Some(travel_distance(pgm, wp)))
    )
}

const WAYPOINTS: &str = "roygbv";

#[derive(Debug)]
struct WayPoint {
    sw: usize,
}

impl WayPoint {
    fn new(c: char) -> Option<WayPoint> {
        WAYPOINTS.find(c).and_then(|sw| Some(WayPoint { sw }))
    }
    fn travel(&self, c: char) -> Option<(usize, WayPoint)> {
        WAYPOINTS.find(c).and_then(|dw| {
            Some((
                match self.sw.cmp(&dw) {
                    std::cmp::Ordering::Less => usize::abs_diff(self.sw, dw),
                    std::cmp::Ordering::Equal => 6,
                    std::cmp::Ordering::Greater => WAYPOINTS.len() - self.sw + dw,
                },
                WayPoint { sw: dw },
            ))
        })
    }
}

fn travel_distance(pgm: &str, swp: WayPoint) -> usize {
    pgm.chars()
        .fold((0usize, swp), |(acc, swp), sc| {
            let (s, wd) = swp.travel(sc).unwrap();
            (acc + s, wd)
        })
        .0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn pgm_tests() {
        let pgms = [
            ("obbvb", 16usize),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (pgm, out) in pgms {
            print!("{:?} = ", pgm);
            assert_eq!(travel_distance(pgm, WayPoint::new('r').unwrap()), out);
            println!("{:?}", out);
        }
    }
}
