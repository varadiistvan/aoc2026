use std::{collections::VecDeque, hint::unreachable_unchecked};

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

// fn guess(reqs: &[(usize, char)], check_len: usize, pat: String) -> Option<String> {
//     if check_len < pat.len() {
//         return None;
//     }
//
//     // println!("{pat}");
//
//     let mut smallest = None;
//
//     for char in "roygbv".chars() {
//         let this_guess = pat.clone() + &char.to_string();
//         let mut til_now = String::new();
//         while til_now.len() < check_len {
//             // println!("{check_len}, {til_now}");
//             til_now += &this_guess;
//         }
//
//         if reqs
//             .iter()
//             .all(|req| til_now.chars().nth(req.0).is_some_and(|c| c == req.1))
//         {
//             return Some(pat);
//         }
//
//         let guess = guess(reqs, check_len, pat.clone() + &char.to_string());
//         if guess.as_ref().is_some_and(|_| smallest.as_ref().is_none())
//             || guess.as_ref().is_some_and(|g| {
//                 smallest
//                     .as_ref()
//                     .is_some_and(|s: &String| g.len() < s.len())
//             })
//         {
//             smallest = guess;
//         }
//     }
//     smallest
// }

fn get_reqs(line: &str) -> Vec<(usize, u8)> {
    line.bytes()
        .enumerate()
        .filter(|&(_, color)| color != b'?')
        .collect()
}

fn part_1(file: &str) -> usize {
    let mut acc = 0;
    for line in file.lines() {
        let hard_reqs = get_reqs(line);

        'lengths: for len in 1..=line.len().max(1) {
            let mut slots = vec![b'?'; len];

            for &(i, color) in &hard_reqs {
                let slot = &mut slots[i % len];
                if *slot != b'?' && *slot != color {
                    continue 'lengths;
                }
                *slot = color;
            }

            acc += len;
            break;
        }
    }
    acc
}

fn part_2(file: &str) -> usize {
    let line: String = file.lines().collect();
    let hard_reqs = get_reqs(&line);

    'lengths: for len in 1..(line.len() + 1) {
        let mut slots = vec![b'?'; len];

        for &(i, color) in &hard_reqs {
            let slot = &mut slots[i % len];
            if *slot != b'?' && *slot != color {
                continue 'lengths;
            }
            *slot = color;
        }

        return len;
    }

    unreachable!();
}

mod test {
    use crate::get_reqs;

    #[test]
    fn ex_1() {}
}
