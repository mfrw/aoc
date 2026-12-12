use crate::utils;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

pub struct Solver;

impl utils::Solver<12> for Solver {
    type Part1 = String;

    type Part2 = String;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let (size, rooms, t) = parse(input);
        let half = size / 2;
        let doors = [
            half,
            half * size + size - 1,
            (size - 1) * size + half,
            half * size,
        ];
        let step = |pos: usize, side: usize| -> Option<usize> {
            let (dr, dc) = MOVES[side];
            let r = (pos / size).checked_add_signed(dr)?;
            let c = (pos % size).checked_add_signed(dc)?;
            (r < size && c < size).then_some(r * size + c)
        };

        let mut tables: Vec<[[u64; 4]; 4]> = rooms
            .iter()
            .map(|room| {
                let mut table = [[INF; 4]; 4];
                for (from, &door) in doors.iter().enumerate() {
                    let mut seen = vec![INF; size * size];
                    seen[door] = 0;
                    let mut queue = VecDeque::from([door]);
                    while let Some(pos) = queue.pop_front() {
                        for side in 0..4 {
                            if let Some(next) = step(pos, side) {
                                if room.floor[next] && seen[next] == INF {
                                    seen[next] = seen[pos] + 1;
                                    queue.push_back(next);
                                }
                            }
                        }
                    }
                    for (to, &other) in doors.iter().enumerate() {
                        table[from][to] = seen[other];
                    }
                }
                table
            })
            .collect();

        let mut starts: Vec<Vec<(usize, usize)>> = doors
            .iter()
            .enumerate()
            .map(|(side, &door)| vec![(door, side)])
            .collect();
        starts.push((0..size).map(|r| (r * size, 3)).collect());

        let mut crossing = vec![INF; rooms.len()];
        for _ in 0..9 {
            let mut expanded = vec![[[INF; 4]; 4]; rooms.len()];
            for (name, room) in rooms.iter().enumerate() {
                for (task, sources) in starts.iter().enumerate() {
                    let mut dist = vec![INF; size * size * 4];
                    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = sources
                        .iter()
                        .map(|&(pos, side)| Reverse((0, pos * 4 + side)))
                        .collect();
                    while let Some(Reverse((d, state))) = heap.pop() {
                        if dist[state] != INF {
                            continue;
                        }
                        dist[state] = d;
                        let (pos, side) = (state / 4, state % 4);
                        for (other, &cost) in tables[room.layout[pos]][side].iter().enumerate() {
                            if cost != INF {
                                heap.push(Reverse((d + cost, pos * 4 + other)));
                            }
                        }
                        if let Some(next) = step(pos, side) {
                            heap.push(Reverse((d + 1, next * 4 + (side + 2) % 4)));
                        }
                    }
                    if task < 4 {
                        for (to, &door) in doors.iter().enumerate() {
                            expanded[name][task][to] = dist[door * 4 + to];
                        }
                    } else {
                        crossing[name] = (0..size)
                            .map(|r| dist[(r * size + size - 1) * 4 + 1])
                            .min()
                            .unwrap_or(INF);
                    }
                }
            }
            tables = expanded;
        }
        Ok(crossing[t].to_string())
    }

    fn part2(&self, _input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        Ok("YOLO - Thats a wrap for 2026!".into())
    }
}

const INF: u64 = u64::MAX;
const MOVES: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

struct Room {
    layout: Vec<usize>,
    floor: Vec<bool>,
}

fn parse(input: &str) -> (usize, Vec<Room>, usize) {
    let blocks: Vec<&str> = input.trim().split("\n\n").map(str::trim).collect();
    let mut index = [usize::MAX; 128];
    for (i, header) in blocks.iter().step_by(3).enumerate() {
        index[header.as_bytes()[6] as usize] = i;
    }
    let mut rooms = Vec::new();
    let mut size = 0;
    for chunk in blocks.chunks(3) {
        let (recursive, mundane) = (chunk[1], chunk[2]);
        size = recursive.lines().count();
        let layout = recursive
            .lines()
            .flat_map(|line| line.bytes().map(|b| index[b as usize]))
            .collect();
        let floor = mundane
            .lines()
            .flat_map(|line| line.bytes().map(|b| b == b'.'))
            .collect();
        rooms.push(Room { layout, floor });
    }
    (size, rooms, index[b'T' as usize])
}
