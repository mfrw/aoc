use crate::utils;
use std::{cmp::Reverse, collections::HashMap};

pub struct Solver;

impl utils::Solver<1> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let mut mp = HashMap::new();
        for line in input.lines() {
            let n = line.trim().parse::<usize>()?;
            mp.entry(n).and_modify(|e| *e += 1).or_insert(1);
        }
        let mut sorted: Vec<_> = mp.iter().collect();
        sorted.sort_unstable_by_key(|&(item, count)| (Reverse(count), item));
        let mut ans = 1;
        for (item, _) in sorted.into_iter().take(3) {
            ans = ans * item;
        }
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let mut mp = HashMap::new();
        for line in input.lines() {
            let n = line.trim().parse::<usize>()?;
            mp.entry(n).and_modify(|e| *e += 1).or_insert(1);
        }
        let mut sorted: Vec<_> = mp.iter().collect();
        sorted.sort_unstable_by_key(|&(item, count)| (count, item));
        let mut ans = 1;
        for (item, _) in sorted.into_iter().take(3) {
            ans = ans * item;
        }
        Ok(ans)
    }
}
