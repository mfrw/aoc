use crate::utils;

pub struct Solver;

impl utils::Solver<2> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let wp = "roygbv";
        let mut waypoints = wp.chars().cycle();
        waypoints.next();

        let mut ans = 0;
        for c in input.trim().chars() {
            ans += find_jump(&mut waypoints, c);
        }
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let wp = "roygbv";
        let mut waypoints = wp.chars().cycle();
        waypoints.next();

        let mut ipt = input.trim().chars().collect::<Vec<_>>();
        let order = ['r', 'v', 'b', 'g', 'y', 'o'];
        ipt.sort_unstable_by_key(|&c| order.iter().position(|&x| x == c).unwrap_or(usize::MAX));

        let mut ans = 0;
        for c in ipt {
            ans += find_jump(&mut waypoints, c);
        }
        Ok(ans)
    }
}

fn find_jump(waypoints: &mut std::iter::Cycle<std::str::Chars<'_>>, c: char) -> usize {
    let mut count = 0;
    while let Some(wp) = waypoints.next() {
        count += 1;
        if wp == c {
            break;
        }
    }
    count
}
