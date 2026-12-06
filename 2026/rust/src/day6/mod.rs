use crate::utils;
use crate::utils::grid;
use crate::utils::point;
pub struct Solver;

impl utils::Solver<6> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let mut g = parse(input);
        Ok(g[point::Point::new(20, 20)])
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        todo!()
    }
}

pub fn parse(input: &str) -> grid::Grid<usize> {
    let vs: Vec<(usize, Vec<usize>)> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (left, right) = line.split_once('-').expect("missing '-' delimiter");

            let key = left.trim().parse::<usize>().expect("invalid left number");
            let values = right
                .split(',')
                .map(|n| n.trim().parse::<usize>().expect("invalid right number"))
                .collect();

            (key, values)
        })
        .collect();

    let mut graph = vec![[0; 4]; 2027];
    let mut edges = vec![0; 2027];

    for (from, tos) in vs {
        for to in tos {
            graph[from][edges[from]] = to;
            edges[from] += 1;
            graph[to][edges[to]] = from;
            edges[to] += 1;
        }
    }

    let mut grd = grid::Grid::new(41, 41, 0);
    let mut seen = vec![false; 2027];

    // Find any arbitrary corner.
    let mut light = edges.iter().position(|&count| count == 2).unwrap();
    grd[point::ORIGIN] = light;
    seen[light] = true;

    // Fill in the top edge.
    for x in 1..41 {
        light = *graph[light]
            .iter()
            .find(|&&light| edges[light] <= 3 && !seen[light])
            .unwrap();
        grd[point::Point::new(x, 0)] = light;
        seen[light] = true;
    }

    // Fill in remaining rows.
    for y in 1..41 {
        for x in 0..41 {
            let point = point::Point::new(x, y);
            let above = grd[point + point::UP];
            light = *graph[above].iter().find(|&&light| !seen[light]).unwrap();
            grd[point] = light;
            seen[light] = true;
        }
    }

    grd
}
