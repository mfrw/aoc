use crate::utils;

pub struct Solver;

impl utils::Solver<11> for Solver {
    type Part1 = i64;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let ins = parse(input)?;
        let mut sm = State::new(2026, ins);
        let ans = sm.execute().unwrap();
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        todo!()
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
}

struct State {
    acc: i64,
    instrs: Vec<Instruction>,
}

impl State {
    fn new(acc: i64, instrs: Vec<Instruction>) -> Self {
        Self { acc, instrs }
    }

    fn step(acc: i64, ins: &Instruction) -> i64 {
        let tmp = ins.execute(acc);
        println!("{acc} -> {:?} -> {tmp}", ins);
        tmp
    }

    fn execute(&mut self) -> Option<i64> {
        for ins in &self.instrs {
            let tmp = Self::step(self.acc, ins);
            self.acc = tmp;
        }
        Some(self.acc)
    }
}
