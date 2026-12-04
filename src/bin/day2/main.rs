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
// 6 - abs(2-1) = 5
// abs(0-1) = 1

use std::char;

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

fn main() {
    let pgm = "roygbv"; // std::fs::read_to_string("src/day2/input.txt").unwrap();
    let start = WayPoint::new('r').unwrap();

    let finish = pgm.chars().fold((0usize, start), |(acc, wp), wc| {
        let (s, w) = wp.travel(wc).unwrap();
        println!("{:?}", (&s, &wp.sw, &w.sw, WAYPOINTS));
        (acc + s, w)
    });

    println!("{:?}", finish.0)
}
