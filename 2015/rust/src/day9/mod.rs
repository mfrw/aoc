use crate::utils;
use itertools::Itertools;
use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, space0, u32},
    combinator::all_consuming,
    sequence::tuple,
    Finish, IResult,
};
use std::collections::{HashMap, HashSet};

pub struct Day;

impl utils::Solver<9> for Day {
    type Part1 = u32;

    type Part2 = u32;

    fn part1(&self, i: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let mut distances: HashMap<(&str, &str), u32> = HashMap::new();
        let mut cities: HashSet<&str> = HashSet::new();

        for line in i.lines() {
            if let Ok((_, route)) = parse_line(line) {
                distances.insert((route.from, route.to), route.distance);
                distances.insert((route.to, route.from), route.distance);
                cities.insert(route.from);
                cities.insert(route.to);
            }
        }

        let shortest_distance = cities
            .iter()
            .permutations(cities.len())
            .map(|path| {
                path.windows(2)
                    .map(|pair| distances[&(*pair[0], *pair[1])])
                    .sum::<u32>()
            })
            .min()
            .unwrap_or(0);
        Ok(shortest_distance)
    }

    fn part2(&self, i: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let mut distances: HashMap<(&str, &str), u32> = HashMap::new();
        let mut cities: HashSet<&str> = HashSet::new();

        for line in i.lines() {
            if let Ok((_, route)) = parse_line(line) {
                distances.insert((route.from, route.to), route.distance);
                distances.insert((route.to, route.from), route.distance);
                cities.insert(route.from);
                cities.insert(route.to);
            }
        }

        let longest_distance = cities
            .iter()
            .permutations(cities.len())
            .map(|path| {
                path.windows(2)
                    .map(|pair| distances[&(*pair[0], *pair[1])])
                    .sum::<u32>()
            })
            .max()
            .unwrap_or(0);
        Ok(longest_distance)
    }
}

#[derive(Debug)]
struct DistanceEntry<'a> {
    from: &'a str,
    to: &'a str,
    distance: u32,
}

fn parse_line(i: &str) -> IResult<&str, DistanceEntry> {
    let (remaining, (from, _, _, _, to, _, _, _, distance)) = tuple((
        alpha1,
        space0,
        tag("to"),
        space0,
        alpha1,
        space0,
        tag("="),
        space0,
        u32,
    ))(i)?;
    Ok((remaining, DistanceEntry { from, to, distance }))
}

fn parse_input(i: &str) -> impl Iterator<Item = DistanceEntry> {
    i.lines()
        .map(|l| all_consuming(parse_line)(l).finish().unwrap().1)
}
