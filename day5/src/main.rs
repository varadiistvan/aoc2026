use std::{hint::unreachable_unchecked, sync::LazyLock};

use regex::Regex;

#[cfg(debug_assertions)]
const fn get_file() -> &'static str {
    include_str!("../input2.txt")
}

#[cfg(not(debug_assertions))]
const fn get_file() -> &'static str {
    include_str!("../input.txt")
}

fn main() {
    const FILE: &str = get_file();
    println!("Part 1: {}", part_1(FILE));
    println!("Part 2: {}", part_2(FILE));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Add(usize),
    Mult(usize),
    Div(usize),
    Replace { from: usize, to: usize },
    Oct,
    Backspace,
}

fn to_oct(mut num: usize) -> usize {
    let mut oct = String::new();
    while num > 0 {
        oct += &(num % 8).to_string();
        num /= 8;
    }

    oct.chars().rev().collect::<String>().parse().unwrap()
}

impl Button {
    fn apply(&self, prev: usize) -> usize {
        match self {
            Button::Add(num) => {
                if prev == 0 {
                    *num
                } else {
                    (prev.to_string() + &num.to_string()).parse().unwrap()
                }
            }
            Button::Mult(num) => prev * num,
            Button::Div(num) => prev / num,
            Button::Replace { from, to } => {
                let from_dig = from.to_string().chars().next().unwrap();
                let to_dig = to.to_string().chars().next().unwrap();
                prev.to_string()
                    .chars()
                    .map(|d| if d == from_dig { to_dig } else { d })
                    .collect::<String>()
                    .parse()
                    .unwrap()
            }
            Button::Oct => to_oct(prev),
            Button::Backspace => {
                if prev < 10 {
                    0
                } else {
                    prev.to_string()
                        .chars()
                        .take(prev.to_string().len() - 1)
                        .collect::<String>()
                        .parse()
                        .unwrap()
                }
            }
        }
    }
}

static PATT_ADD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\]").unwrap());
static PATT_MULT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*\d+\]").unwrap());
static PATT_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\/\d+\]").unwrap());
static PATT_REPLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\->\d+\]").unwrap());
static PATT_OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[oct\]").unwrap());
static PATT_BACKSPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[bksp\]").unwrap());
static PATT_NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

fn parse(inp: &str) -> Vec<Button> {
    let parts = inp.split(" ");
    parts
        .map(|part| {
            if PATT_ADD.is_match(part) {
                let num = PATT_NUM.find(part).unwrap().as_str().parse().unwrap();
                Button::Add(num)
            } else if PATT_MULT.is_match(part) {
                let num = PATT_NUM.find(part).unwrap().as_str().parse().unwrap();
                Button::Mult(num)
            } else if PATT_DIV.is_match(part) {
                let num = PATT_NUM.find(part).unwrap().as_str().parse().unwrap();
                Button::Div(num)
            } else if PATT_REPLACE.is_match(part) {
                let mut matches = PATT_NUM.find_iter(part);
                let num1 = matches.next().unwrap().as_str().parse().unwrap();
                let num2 = matches.next().unwrap().as_str().parse().unwrap();
                Button::Replace {
                    from: num1,
                    to: num2,
                }
            } else if PATT_OCT.is_match(part) {
                Button::Oct
            } else if PATT_BACKSPACE.is_match(part) {
                Button::Backspace
            } else {
                unreachable!("{part:?} is cringe")
            }
        })
        .collect()
}

fn part_1(file: &str) -> usize {
    let buttons = parse(file);
    println!("{buttons:?}");
    todo!()
}

fn part_2(file: &str) -> usize {
    todo!()
}

mod test {

    #[test]
    fn ex_1() {
        assert_eq!(super::to_oct(123), 173);
        assert_eq!(super::to_oct(173), 255);
    }

    #[test]
    fn ex_2() {
        assert_eq!(super::Button::Add(3).apply(0), 3);
        assert_eq!(super::Button::Add(3).apply(3), 33);

        assert_eq!(super::Button::Mult(11).apply(0), 0);
        assert_eq!(super::Button::Mult(11).apply(123), 1353);

        assert_eq!(super::Button::Div(7).apply(118), 16);
        assert_eq!(super::Button::Div(7).apply(16), 2);

        assert_eq!(super::Button::Replace { from: 1, to: 8 }.apply(101), 808);
        assert_eq!(super::Button::Replace { from: 0, to: 8 }.apply(0), 8);

        assert_eq!(super::Button::Oct.apply(123), 173);
        assert_eq!(super::Button::Oct.apply(173), 255);

        assert_eq!(super::Button::Backspace.apply(26), 2);
        assert_eq!(super::Button::Backspace.apply(2), 0);
        assert_eq!(super::Button::Backspace.apply(0), 0);
    }
}
