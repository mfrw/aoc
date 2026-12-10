use crate::utils;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

pub struct Solver;

impl utils::Solver<10> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let ipt = input
            .split("\n\n")
            .map(|m| {
                m.lines()
                    .map(|l| {
                        l.chars()
                            .map(|c| match c {
                                '.' => Tile::Path,
                                '#' => Tile::Crystal,
                                '@' => Tile::Robot,
                                'S' => Tile::Shelter,
                                _ => unreachable!(),
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let mut output = 1usize;
        for map in &ipt {
            let robots = map
                .iter()
                .enumerate()
                .flat_map(|(i, l)| l.iter().enumerate().map(move |(j, &t)| ([i, j], t)))
                .filter(|(_, t)| *t == Tile::Robot)
                .map(|(loc, _)| loc)
                .collect::<Vec<_>>();
            let mut instructions = 0;
            'outer: for start in robots {
                let mut visited = HashSet::from([start]);
                let mut queue = VecDeque::from([(start, 0)]);
                while let Some(([i, j], dist)) = queue.pop_front() {
                    if map[i][j] == Tile::Shelter {
                        instructions += dist;
                        continue 'outer;
                    }
                    for [di, dj] in [[-1, 0], [0, -1], [0, 1], [1, 0]] {
                        let Some(ni) = i.checked_add_signed(di) else {
                            continue;
                        };
                        let Some(nj) = j.checked_add_signed(dj) else {
                            continue;
                        };
                        if ni >= map.len() || nj >= map[0].len() {
                            continue;
                        }
                        let next = [ni, nj];
                        if map[ni][nj] == Tile::Crystal || !visited.insert(next) {
                            continue;
                        }
                        queue.push_back((next, dist + 1));
                    }
                }
                unreachable!()
            }
            output *= instructions;
        }
        Ok(output)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let ipt = input
            .split("\n\n")
            .map(|m| {
                m.lines()
                    .map(|l| {
                        l.chars()
                            .map(|c| match c {
                                '.' => Tile::Path,
                                '#' => Tile::Crystal,
                                '@' => Tile::Robot,
                                'S' => Tile::Shelter,
                                _ => unreachable!(),
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let mut output = 1;
        for map in ipt {
            let robots = map
                .iter()
                .enumerate()
                .flat_map(|(i, l)| l.iter().enumerate().map(move |(j, &t)| ([i, j], t)))
                .filter(|(_, t)| *t == Tile::Robot)
                .map(|(loc, _)| loc)
                .collect::<HashSet<_>>();
            let mut dist_map = map
                .iter()
                .map(|r| vec![usize::MAX; r.len()])
                .collect::<Vec<_>>();
            let mut queue = VecDeque::new();
            for (i, r) in map.iter().enumerate() {
                for (j, &t) in r.iter().enumerate() {
                    if t == Tile::Shelter {
                        dist_map[i][j] = 0;
                        queue.push_back([i, j]);
                    }
                }
            }
            while let Some([i, j]) = queue.pop_front() {
                let next_dist = dist_map[i][j] + 1;
                for [di, dj] in [[-1, 0], [0, -1], [0, 1], [1, 0]] {
                    let Some(ni) = i.checked_add_signed(di) else {
                        continue;
                    };
                    let Some(nj) = j.checked_add_signed(dj) else {
                        continue;
                    };
                    if ni >= map.len() || nj >= map[0].len() {
                        continue;
                    }
                    if map[ni][nj] == Tile::Crystal || dist_map[ni][nj] != usize::MAX {
                        continue;
                    }
                    dist_map[ni][nj] = next_dist;
                    queue.push_back([ni, nj]);
                }
            }
            let h = |state: &Vec<[usize; 2]>| {
                state
                    .iter()
                    .map(|&[i, j]| dist_map[i][j])
                    .max()
                    .unwrap_or(0)
            };
            let mut start = robots.into_iter().collect::<Vec<_>>();
            start.sort_unstable();
            assert_ne!(h(&start), usize::MAX);
            let mut queue = BinaryHeap::from([Reverse((h(&start), 0, start.clone()))]);
            let mut best = HashMap::from([(start, 0)]);
            let mut instructions = 0;
            let mut found = false;
            while let Some(Reverse((_, dist, robots))) = queue.pop() {
                if best.get(&robots).copied() != Some(dist) {
                    continue;
                }
                if robots.iter().all(|&[i, j]| map[i][j] == Tile::Shelter) {
                    instructions = dist;
                    found = true;
                    break;
                }
                for [di, dj] in [[-1, 0], [0, -1], [0, 1], [1, 0]] {
                    let mut next = Vec::with_capacity(robots.len());
                    for &[i, j] in &robots {
                        next.push(match (i.checked_add_signed(di), j.checked_add_signed(dj)) {
                            (Some(ni), Some(nj))
                                if ni < map.len()
                                    && nj < map[0].len()
                                    && map[ni][nj] != Tile::Crystal =>
                            {
                                [ni, nj]
                            }
                            _ => [i, j],
                        });
                    }
                    next.sort_unstable();
                    if next == robots {
                        continue;
                    }
                    let next_dist: usize = dist + 1;
                    if best.get(&next).is_some_and(|&known| known <= next_dist) {
                        continue;
                    }
                    let h = h(&next);
                    best.insert(next.clone(), next_dist);
                    queue.push(Reverse((next_dist.saturating_add(h), next_dist, next)));
                }
            }
            assert!(found);
            output *= instructions;
        }
        Ok(output)
    }
}
