use crate::utils;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, digit1, space0, space1},
    combinator::{map_res, opt, recognize},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};
use std::collections::HashSet;

pub struct Solver;

impl utils::Solver<5> for Solver {
    type Part1 = i32;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let cmds = parse_tokens_line(input)?;
        let mut hs = HashSet::new();
        let perms = cmds.iter().cloned().permutations(3).collect::<Vec<_>>();
        for cs in perms {
            let mut acc = 0;
            for c in cs {
                acc = c.execute(acc)?;
                hs.insert(acc);
            }
        }

        let ans = hs.into_iter().sum();
        Ok(ans)
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        todo!()
    }
}

#[derive(Clone, Debug)]
enum Cmd {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

impl Cmd {
    fn execute(self, acc: i32) -> Result<i32, String> {
        match self {
            Cmd::Append(nr) => Self::append(acc, nr),
            Cmd::Multiply(nr) => Self::multiply(acc, nr),
            Cmd::Divide(nr) => Self::divide(acc, nr),
            Cmd::Replace { from: f, to: t } => Self::replace(acc, f, t),
            Cmd::Octal => Self::octal(acc),
            Cmd::Backspace => Self::backspace(acc),
        }
    }
    fn append(acc: i32, nr: i32) -> Result<i32, String> {
        Ok(acc * 10 + nr)
    }

    fn multiply(acc: i32, nr: i32) -> Result<i32, String> {
        Ok(acc * nr)
    }

    fn divide(acc: i32, nr: i32) -> Result<i32, String> {
        Ok(acc / nr)
    }

    fn replace(value: i32, from: u8, to: u8) -> Result<i32, String> {
        if from > 9 || to > 9 {
            return Err("from and to digits must be in 0..=9".to_string());
        }

        if value == 0 {
            return Ok(if from == 0 { i32::from(to) } else { 0 });
        }

        let is_negative = value < 0;
        let from_i32 = i32::from(from);
        let to_i32 = i32::from(to);

        let mut acc: i32 = 0;
        let mut place: i32 = 1;

        // Work in negative space so `i32::MIN` (-2_147_483_648) never overflows on negation.
        let mut n = if is_negative { value } else { -value };

        while n < 0 {
            // `n % 10` is in -9..=0, so negate it to get the positive digit in 0..=9.
            let digit = -(n % 10);
            let mapped_digit = if digit == from_i32 { to_i32 } else { digit };

            let neg_place = place.checked_neg().ok_or("place value overflows i32")?;
            let term = mapped_digit
                .checked_mul(neg_place)
                .ok_or("result overflows i32")?;
            acc = acc.checked_add(term).ok_or("result overflows i32")?;

            n /= 10;
            if n < 0 {
                place = place.checked_mul(10).ok_or("place value overflows i32")?;
            }
        }

        if is_negative {
            Ok(acc)
        } else {
            acc.checked_neg().ok_or("result overflows i32".to_string())
        }
    }

    fn octal(acc: i32) -> Result<i32, String> {
        if acc == 0 {
            return Ok(0);
        }

        let is_negative = acc < 0;
        let mut n = if is_negative { acc } else { -acc };
        let mut result: i32 = 0;
        let mut place: i32 = 1;

        while n < 0 {
            // Remainder in Rust has the sign of the dividend (so `n % 8` is in -7..=0).
            let neg_oct_digit = n % 8;

            let neg_term = neg_oct_digit
                .checked_mul(place)
                .ok_or("octal representation overflows i32")?;
            result = result
                .checked_add(neg_term)
                .ok_or("octal representation overflows i32")?;

            n /= 8;
            if n < 0 {
                place = place
                    .checked_mul(10)
                    .ok_or("octal representation overflows i32")?;
            }
        }

        if is_negative {
            Ok(result)
        } else {
            result
                .checked_neg()
                .ok_or("octal representation overflows i32".to_owned())
        }
    }
    fn backspace(acc: i32) -> Result<i32, String> {
        acc.checked_div(10).ok_or("division overflow".to_string())
    }
}

#[derive(Debug)]
struct StateMachine {
    acc: i32,
}

impl StateMachine {
    fn new(acc: i32) -> Self {
        Self { acc }
    }

    fn execute(&mut self, cmd: Cmd) -> Result<(), String> {
        let acc = self.acc;
        self.acc = cmd.execute(acc)?;
        Ok(())
    }
}

fn signed_i32(input: &str) -> IResult<&str, i32> {
    map_res(recognize(preceded(opt(char('-')), digit1)), |s: &str| {
        s.parse::<i32>()
    })
    .parse(input)
}

fn u8_digit(input: &str) -> IResult<&str, u8> {
    map_res(digit1, |s: &str| s.parse::<u8>()).parse(input)
}

fn bracket_int(input: &str) -> IResult<&str, Cmd> {
    delimited(
        char('['),
        preceded(space0, signed_i32),
        preceded(space0, char(']')),
    )
    .map(Cmd::Append)
    .parse(input)
}

fn bracket_ptr(input: &str) -> IResult<&str, Cmd> {
    delimited(
        char('['),
        preceded(space0, preceded(tag("*"), preceded(space0, signed_i32))),
        preceded(space0, char(']')),
    )
    .map(Cmd::Multiply)
    .parse(input)
}

fn bracket_drop_right(input: &str) -> IResult<&str, Cmd> {
    delimited(
        char('['),
        preceded(space0, preceded(char('/'), preceded(space0, signed_i32))),
        preceded(space0, char(']')),
    )
    .map(Cmd::Divide)
    .parse(input)
}

fn bracket_replace_digit(input: &str) -> IResult<&str, Cmd> {
    let mapping = separated_pair(u8_digit, delimited(space0, tag("->"), space0), u8_digit)
        .map(|(from, to)| Cmd::Replace { from, to });

    delimited(
        char('['),
        preceded(space0, mapping),
        preceded(space0, char(']')),
    )
    .parse(input)
}

fn bracket_oct(input: &str) -> IResult<&str, Cmd> {
    delimited(char('['), delimited(space0, tag("oct"), space0), char(']'))
        .map(|_| Cmd::Octal)
        .parse(input)
}

fn bracket_bksp(input: &str) -> IResult<&str, Cmd> {
    delimited(char('['), delimited(space0, tag("bksp"), space0), char(']'))
        .map(|_| Cmd::Backspace)
        .parse(input)
}

pub fn parse_tokens_line(input: &str) -> Result<Vec<Cmd>, String> {
    let (_, items) = delimited(
        space0,
        separated_list0(
            space1,
            alt((
                bracket_ptr,
                bracket_int,
                bracket_drop_right,
                bracket_replace_digit,
                bracket_oct,
                bracket_bksp,
            )),
        ),
        space0,
    )
    .parse(input)
    .map_err(|e| format!("parsing error {e}"))?;
    Ok(items)
}
