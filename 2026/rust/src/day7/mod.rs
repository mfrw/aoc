use crate::utils;
use std::{
    collections::HashMap,
    ops::{Add, Div, Mul, Sub},
};
pub struct Solver;

impl utils::Solver<7> for Solver {
    type Part1 = String;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let rules: HashMap<_, _> = parse(input)?.into_iter().collect();
        Ok(fmt(pos("SHOVEL", &rules, &mut HashMap::new())))
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        todo!()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    const ZERO: Frac = Frac { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Frac {
        let g = gcd(num, den) * den.signum();
        Frac {
            num: num / g,
            den: den / g,
        }
    }

    fn int(n: i64) -> Frac {
        Frac::new(n as i128, 1)
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.num * o.num, self.den * o.den)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.num * o.den, self.den * o.num)
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

type Point = [Frac; 2];

/// A location rule.
#[derive(Clone, Copy, Debug)]
pub enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

fn point(s: &str) -> Result<Point, Box<dyn std::error::Error>> {
    let (x, y) = s.split_once(',').ok_or("Split Error")?;
    Ok([Frac::int(x.parse()?), Frac::int(y.parse()?)])
}

pub fn parse(input: &str) -> Result<Vec<(&str, Rule<'_>)>, Box<dyn std::error::Error>> {
    input
        .lines()
        .map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            let rule = match t.as_slice() {
                [_, "is", "at", p] => Rule::At(point(p)?),
                [_, "is", "between", a, "and", b] => Rule::Between(a, b),
                [_, "is", d, "from", base] => Rule::From(point(d)?, base),
                _ => unreachable!("bad line: {line}"),
            };
            Ok((t[0], rule))
        })
        .collect()
}

fn fmt(p: Point) -> String {
    format!("{},{}", p[0], p[1])
}

fn pos<'a>(
    name: &'a str,
    rules: &HashMap<&'a str, Rule<'a>>,
    cache: &mut HashMap<&'a str, Point>,
) -> Point {
    if let Some(&p) = cache.get(name) {
        return p;
    }
    let p = match rules[name] {
        Rule::At(p) => p,
        Rule::From(d, base) => {
            let b = pos(base, rules, cache);
            [b[0] + d[0], b[1] + d[1]]
        }
        Rule::Between(a, b) => {
            let (a, b) = (pos(a, rules, cache), pos(b, rules, cache));
            let two = Frac::int(2);
            [(a[0] + b[0]) / two, (a[1] + b[1]) / two]
        }
    };
    cache.insert(name, p);
    p
}
