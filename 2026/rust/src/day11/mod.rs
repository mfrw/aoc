use crate::utils;

pub struct Solver;

impl utils::Solver<11> for Solver {
    type Part1 = i64;

    type Part2 = i64;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let ins = parse(input)?;
        let mut sm = State::new(2026, ins);
        let ans = sm.execute().unwrap();
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let ins = parse(input)?;
        let ans = State::find_inputs_for_target(2026, ins);
        let mut total = 0;
        for a in ans {
            total += a.end - a.start;
        }
        Ok(total)
    }
}

#[derive(Debug)]
enum Operation {
    Add,
    Sub,
}

#[derive(Debug)]
enum Expression {
    Lt(i64),
    Gt(i64),
}

impl Expression {
    fn set(&mut self, threshold: i64) -> Self {
        match self {
            Expression::Gt(_) => Expression::Gt(threshold),
            Expression::Lt(_) => Expression::Lt(threshold),
        }
    }
}

#[derive(Debug)]
struct Instruction {
    a: i64,
    op: Operation,
    cond: Option<Expression>,
}

fn parse(input: &str) -> Result<Vec<Instruction>, String> {
    let mut ins = vec![];
    for (idx, line) in input.lines().enumerate() {
        let mut i = 0;
        let tokens: Vec<_> = line.split_whitespace().collect();
        while i < tokens.len() {
            if tokens.get(i) != Some(&"acc") || tokens.get(i + 1) != Some(&"=") {
                return Err(format!(
                    "Expected 'acc =' at token index:{} line:{}",
                    i, idx
                ));
            }
            i += 2;

            let (op, operand) = match (tokens.get(i), tokens.get(i + 1), tokens.get(i + 2)) {
                (Some(&"acc"), Some(&"+"), Some(num_str)) => {
                    let n = num_str
                        .parse::<i64>()
                        .map_err(|_| format!("Invalid integer: {}", num_str))?;
                    i += 3;
                    (Operation::Add, n)
                }
                (Some(num_str), Some(&"-"), Some(&"acc")) => {
                    let n = num_str
                        .parse::<i64>()
                        .map_err(|_| format!("Invalid integer: {}", num_str))?;
                    i += 3;
                    (Operation::Sub, n)
                }
                _ => {
                    return Err(format!(
                        "Invalid assignment RHS near token index:{}, line:{}",
                        i, idx
                    ));
                }
            };

            let condition = if tokens.get(i) == Some(&"if") {
                if tokens.get(i + 1) != Some(&"acc") {
                    return Err(format!(
                        "Expected 'acc' after 'if' at token index {}",
                        i + 1
                    ));
                }
                let mut cmp = match tokens.get(i + 2) {
                    Some(&"<") => Expression::Lt(0),
                    Some(&">") => Expression::Gt(0),
                    other => return Err(format!("Unexpected comparator: {:?}", other)),
                };
                let threshold = tokens
                    .get(i + 3)
                    .ok_or("Missing condition threshold")?
                    .parse::<i64>()
                    .map_err(|_| "Invalid threshold integer")?;
                i += 4;
                Some(cmp.set(threshold))
            } else {
                None
            };
            ins.push(Instruction {
                a: operand,
                op: op,
                cond: condition,
            });
        }
    }
    Ok(ins)
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        let should_run = match self.cond {
            Some(Expression::Lt(val)) => acc < val,
            Some(Expression::Gt(val)) => acc > val,
            None => true,
        };
        if !should_run {
            acc
        } else {
            match self.op {
                Operation::Add => acc + self.a,
                Operation::Sub => self.a - acc,
            }
        }
    }

    fn preimage_interval(&self, out: Interval) -> Vec<Interval> {
        // Domain of `x` where condition is TRUE vs FALSE
        let (true_dom, false_dom) = match &self.cond {
            Some(Expression::Lt(threshold)) => (
                Interval::new(i64::MIN, *threshold),
                Interval::new(*threshold, i64::MAX),
            ),
            Some(Expression::Gt(threshold)) => (
                Interval::new(threshold.saturating_add(1), i64::MAX),
                Interval::new(i64::MIN, threshold.saturating_add(1)),
            ),
            None => (
                Some(Interval {
                    start: i64::MIN,
                    end: i64::MAX,
                }),
                None,
            ),
        };

        let mut res = Vec::with_capacity(2);

        // Branch 1: Statement executed. Invert f(x) over `out`, then intersect with `true_dom`.
        if let Some(t_dom) = true_dom {
            let inverted_out = match self.op {
                // out = x + k  =>  x = out - k
                Operation::Add => Interval::new(out.start - self.a, out.end - self.a),
                // out = k - x  =>  x in [k - out.end + 1, k - out.start + 1)
                Operation::Sub => Interval::new(self.a - out.end + 1, self.a - out.start + 1),
            };
            if let Some(valid) = inverted_out.and_then(|iv| iv.intersect(t_dom)) {
                res.push(valid);
            }
        }

        // Branch 2: Statement skipped (x == out). Intersect `out` with `false_dom`.
        if let Some(f_dom) = false_dom {
            if let Some(valid) = out.intersect(f_dom) {
                res.push(valid);
            }
        }

        res
    }
}

struct State {
    acc: i64,
    instrs: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    start: i64,
    end: i64,
}

impl Interval {
    fn new(start: i64, end: i64) -> Option<Self> {
        (start < end).then_some(Self { start, end })
    }

    fn intersect(self, other: Self) -> Option<Self> {
        Self::new(self.start.max(other.start), self.end.min(other.end))
    }
}

/// Normalizes a list of intervals by sorting and coalescing adjacent/overlapping ranges.
fn normalize(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();
    let mut merged = vec![intervals[0]];
    for curr in intervals.into_iter().skip(1) {
        let last = merged.last_mut().unwrap();
        if curr.start <= last.end {
            last.end = last.end.max(curr.end);
        } else {
            merged.push(curr);
        }
    }
    merged
}

impl State {
    fn new(acc: i64, instrs: Vec<Instruction>) -> Self {
        Self { acc, instrs }
    }

    fn step(acc: i64, ins: &Instruction) -> i64 {
        let tmp = ins.execute(acc);
        tmp
    }

    fn execute(&mut self) -> Option<i64> {
        for ins in &self.instrs {
            let tmp = Self::step(self.acc, ins);
            self.acc = tmp;
        }
        Some(self.acc)
    }

    fn find_inputs_for_target(target: i64, instructions: Vec<Instruction>) -> Vec<Interval> {
        let mut intervals = vec![Interval {
            start: target,
            end: target + 1,
        }];

        for stmt in instructions.iter().rev() {
            let mut next = Vec::with_capacity(intervals.len() + 2);
            for iv in intervals {
                next.extend(stmt.preimage_interval(iv));
            }
            intervals = normalize(next);
        }

        intervals
    }
}
