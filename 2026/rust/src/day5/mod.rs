use crate::utils;
pub struct Solver;

impl utils::Solver<5> for Solver {
    type Part1 = usize;

    type Part2 = usize;

    fn part1(&self, input: &str) -> Result<Self::Part1, Box<dyn std::error::Error>> {
        let input = input
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split("] [")
            .collect::<Vec<_>>();
        let mut buttons = vec![];
        for i in input {
            buttons.push(match i {
                "oct" => Button::Octal,
                "bksp" => Button::Backspace,
                i if i.len() == 1 => Button::Append(i.parse().unwrap()),
                i if i.starts_with('*') => {
                    Button::Multiply(i.trim_start_matches('*').parse().unwrap())
                }
                i if i.starts_with('/') => {
                    Button::Divide(i.trim_start_matches('/').parse().unwrap())
                }
                i if let Some((a, b)) = i.split_once("->") => {
                    Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                }
                _ => unreachable!(),
            })
        }
        let mut screens = HashSet::new();
        screens.insert(Screen::default());
        for _ in 0..3 {
            let mut union = HashSet::new();
            for s in &screens {
                for &b in &buttons {
                    union.insert(s.exec(b));
                }
            }
            screens.extend(union);
        }
        Ok(screens.iter().map(|s| s.0).sum::<usize>())
    }

    fn part2(&self, input: &str) -> Result<Self::Part2, Box<dyn std::error::Error>> {
        let input = input
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split("] [")
            .collect::<Vec<_>>();
        let mut buttons = vec![];
        for i in input {
            buttons.push(match i {
                "oct" => Button::Octal,
                "bksp" => Button::Backspace,
                i if i.len() == 1 => Button::Append(i.parse().unwrap()),
                i if i.starts_with('*') => {
                    Button::Multiply(i.trim_start_matches('*').parse().unwrap())
                }
                i if i.starts_with('/') => {
                    Button::Divide(i.trim_start_matches('/').parse().unwrap())
                }
                i if let Some((a, b)) = i.split_once("->") => {
                    Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                }
                _ => unreachable!(),
            })
        }
        let mut screens = HashSet::new();
        let mut buf = HashSet::new();
        screens.insert(Screen::default());
        buf.insert(Screen::default());
        while !buf.is_empty() {
            let mut union = HashSet::new();
            for s in &buf {
                for &b in &buttons {
                    if !screens.contains(&s.exec(b)) {
                        union.insert(s.exec(b));
                    }
                }
            }
            screens.extend(&union);
            buf = union;
        }
        Ok(screens.iter().map(|s| s.0).sum::<usize>())
    }
}
use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

#[derive(Default, PartialEq, Eq, Hash, Clone, Copy)]
#[repr(transparent)]
struct Screen(usize);
impl Screen {
    fn exec(&self, button: Button) -> Self {
        match button {
            Button::Append(a) => {
                if self.0 < 1000 {
                    Self(self.0 * 10 + a as usize)
                } else {
                    *self
                }
            }
            Button::Multiply(a) => {
                if (self.0 * a as usize) < 10000 {
                    Self(self.0 * a as usize)
                } else {
                    *self
                }
            }
            Button::Divide(a) => Self(self.0 / a as usize),
            Button::Replace(a, b) => {
                let mut copy = *self;
                let mut tmp = vec![];
                if copy.0 == 0 {
                    tmp.push(0);
                }
                while copy.0 > 0 {
                    tmp.push((copy.0 % 10) as u8);
                    copy.0 /= 10;
                }
                while let Some(d) = tmp.pop() {
                    copy.0 *= 10;
                    copy.0 += (if d == a { b } else { d }) as usize;
                }
                copy
            }
            Button::Octal => {
                let mut copy = *self;
                let mut tmp = vec![];
                while copy.0 > 0 {
                    tmp.push((copy.0 & 0b111) as u8);
                    copy.0 >>= 3;
                }
                if tmp.len() > 4 {
                    return *self;
                }
                while let Some(d) = tmp.pop() {
                    copy.0 *= 10;
                    copy.0 += d as usize;
                }
                copy
            }
            Button::Backspace => Self(self.0 / 10),
        }
    }
}
