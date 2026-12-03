use crate::utils;

pub struct Solver;

impl utils::Solver<3> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let forest = parse_input(input).unwrap();
        let width = forest[0].len();
        let height = forest.len();

        let grid = forest
            .into_iter()
            .flat_map(|l| l.into_iter())
            .collect::<Vec<_>>();

        let mut squares = Vec::new();
        let mut total = 0;
        for y in 0..height {
            for x in 0..width {
                if grid[y * width + x] == '#' {
                    for x2 in x + 1..width {
                        if grid[y * width + x2] == '#'
                            && y + (x2 - x) < height
                            && grid[(y + (x2 - x)) * width + x] == '#'
                            && y + (x2 - x) < height
                            && grid[(y + (x2 - x)) * width + x2] == '#'
                        {
                            total += 1;
                        }
                    }
                    squares.push((x as isize, y as isize));
                }
            }
        }

        Ok(total)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let forest = parse_input(input).unwrap();
        let width = forest[0].len();
        let height = forest.len();

        let grid = forest
            .into_iter()
            .flat_map(|l| l.into_iter())
            .collect::<Vec<_>>();

        let mut squares = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if grid[y * width + x] == '#' {
                    squares.push((x as isize, y as isize));
                }
            }
        }

        let mut total = 0;
        for (ia, sa) in squares.iter().enumerate() {
            for sb in squares.iter().skip(ia + 1) {
                let dx = sb.0 - sa.0;
                let dy = sb.1 - sa.1;

                let bottom_right_x = sb.0 - dy;
                let bottom_right_y = sb.1 + dx;
                let bottom_left_x = sa.0 - dy;
                let bottom_left_y = sa.1 + dx;

                if bottom_right_x >= 0
                    && bottom_right_x < width as isize
                    && bottom_right_y >= 0
                    && bottom_right_y < height as isize
                    && grid[(bottom_right_y * width as isize + bottom_right_x) as usize] == '#'
                    && bottom_left_x >= 0
                    && bottom_left_x < width as isize
                    && bottom_left_y >= 0
                    && bottom_left_y < height as isize
                    && grid[(bottom_left_y * width as isize + bottom_left_x) as usize] == '#'
                {
                    total += 1;
                }
            }
        }
        Ok(total / 2)
    }
}

fn parse_input(input: &str) -> Option<Vec<Vec<char>>> {
    let mut ipt = vec![];
    for line in input.lines() {
        ipt.push(line.chars().collect::<Vec<_>>());
    }
    Some(ipt)
}
