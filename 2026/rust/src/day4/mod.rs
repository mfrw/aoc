use crate::utils;

pub struct Solver;

impl utils::Solver<4> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let mut ans = 0;
        for line in input.lines() {
            ans += instructions(line);
        }
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        Ok(instructions(&input.lines().collect::<String>()))
    }
}

fn instructions(line: &str) -> usize {
    let barcode = line.as_bytes();
    let repeat = |size: usize| {
        (0..size).all(|i| {
            let mut colors = barcode[i..].iter().step_by(size).filter(|&&c| c != b'?');
            colors
                .next()
                .is_none_or(|first| colors.all(|color| color == first))
        })
    };

    (1..barcode.len())
        .find(|&size| repeat(size))
        .unwrap_or(barcode.len())
}
