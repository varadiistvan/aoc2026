use std::hint::unreachable_unchecked;

#[cfg(debug_assertions)]
const fn get_file() -> &'static str {
    include_str!("../input2.txt")
}

#[cfg(not(debug_assertions))]
const fn get_file() -> &'static str {
    include_str!("../input.txt")
}

const PATT: &str = "roygbv";

fn dist_to(start: char, dest: char) -> isize {
    // print!("Started at {start}, ended at {dest}");
    if start == dest {
        // println!(" in 6 steps");
        return 6;
    }

    let start_index: isize = unsafe {
        PATT.find(start)
            .unwrap_unchecked()
            .try_into()
            .unwrap_unchecked()
    };
    let stop_index: isize = unsafe {
        println!("{dest}");
        PATT.find(dest)
            .unwrap_unchecked()
            .try_into()
            .unwrap_unchecked()
    };

    let diff = (stop_index - start_index).rem_euclid(6);
    // println!(" in {diff} steps");
    diff
}

fn main() {
    const FILE: &str = get_file();
    println!("Part 1: {}", part_1(FILE));
    println!("Part 2: {}", part_2(FILE));
}

fn part_1(file: &str) -> usize {
    let mut cur = 'r';
    let mut sum = 0;
    for next_char in file.chars() {
        if !PATT.contains(next_char) {
            println!("Weird-ahh char {next_char}, skipping");
            continue;
        }
        sum += dist_to(cur, next_char);
        cur = next_char;
    }

    sum as usize
}

fn part_2(file: &str) -> usize {
    let mut actual_instruction = String::new();
    for looking_for in "rvbgyo".chars() {
        let count = file.chars().fold(
            0,
            |acc, next| if next == looking_for { acc + 1 } else { acc },
        );
        actual_instruction.extend(vec![looking_for; count]);
    }

    println!("{actual_instruction}");

    part_1(&actual_instruction)
}

mod test {

    #[test]
    fn ex_1() {
        const FILE: &str = r#"vrvbvg"#;

        let res = super::part_2(FILE);
        assert_eq!(res, 33);
    }
}
