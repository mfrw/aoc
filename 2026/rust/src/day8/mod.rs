use crate::utils;
pub struct Solver;

impl utils::Solver<8> for Solver {
    type Part1 = String;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let parsed = parse(input).unwrap();
        let mut n = 0;
        let mut l = 1;
        let mut chars = parsed.0.chars().collect::<Vec<char>>();
        while chars.len() < parsed.1 + parsed.2 {
            let seq = chars[n..n + l].into_iter().cloned().collect::<Vec<_>>();
            for i in 0..l {
                chars.push(seq[l - 1 - i]);
            }
            n += 1;
            l += 1;
        }
        let ans = chars[parsed.1 - 1..parsed.1 + parsed.2 - 1]
            .into_iter()
            .collect::<String>();
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        todo!()
    }
}

fn parse(input: &str) -> Option<(String, usize, usize)> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().replace("Seed: ", "");
    let start = lines
        .next()
        .unwrap()
        .replace("Password start: ", "")
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .replace("Password length: ", "")
        .parse()
        .unwrap();
    Some((seed, start, length))
}
