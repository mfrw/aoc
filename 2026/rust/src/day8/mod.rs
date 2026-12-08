use crate::utils;
pub struct Solver;

impl utils::Solver<8> for Solver {
    type Part1 = String;

    type Part2 = String;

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
        let parsed = parse(input).unwrap();
        Ok(find((parsed.0, parsed.1 + 100000000000000, parsed.2)))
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

fn find(parsed: (String, usize, usize)) -> String {
    let seed = parsed.0.chars().collect::<Vec<char>>();
    (parsed.1 - 1..parsed.1 + parsed.2 - 1)
        .map(|p| seed[resolve(p, seed.len())])
        .collect()
}

fn resolve(mut p: usize, seed_len: usize) -> usize {
    while p >= seed_len {
        let q = p - seed_len;
        // Block k (length k) starts at offset k(k-1)/2 past the seed.
        let mut k = (2.0 * q as f64).sqrt() as usize + 1;
        while k * (k - 1) / 2 > q {
            k -= 1;
        }
        while k * (k + 1) / 2 <= q {
            k += 1;
        }
        let i = q - k * (k - 1) / 2;
        // Block k is chars[k-1..2k-1] reversed.
        p = 2 * k - 2 - i;
    }
    p
}
