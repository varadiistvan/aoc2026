use std::hint::unreachable_unchecked;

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

fn part_1(file: &str) -> usize {
    let mut map: Vec<(usize, usize)> = Vec::new();
    for line in file.lines() {
        let id = unsafe { line.parse::<usize>().unwrap_unchecked() };
        if let Some(found) = map.iter_mut().find(|el| el.0 == id) {
            found.1 += 1;
        } else {
            map.push((id, 1));
        }
    }

    let mut biggests = [(0, 0), (0, 0), (0, 0)];
    for tuple in map {
        if biggests[0].1 < tuple.1 {
            biggests[0] = tuple;
            biggests.sort_by_key(|t| t.1);
        }
    }

    println!("{biggests:?}");

    biggests.iter().fold(1, |acc, tup| acc * tup.0)
}

fn part_2(file: &str) -> usize {
    let mut map: Vec<(usize, usize)> = Vec::new();
    for line in file.lines() {
        let id = unsafe { line.parse::<usize>().unwrap_unchecked() };
        if let Some(found) = map.iter_mut().find(|el| el.0 == id) {
            found.1 += 1;
        } else {
            map.push((id, 1));
        }
    }

    let mut smallests = [(0, usize::MAX), (0, usize::MAX), (0, usize::MAX)];
    for tuple in map {
        if smallests[2].1 > tuple.1 {
            smallests[2] = tuple;
            smallests.sort_by_key(|t| t.1);
        }
    }

    smallests.iter().fold(1, |acc, tup| acc * tup.0)
}

mod test {

    // #[test]
    // fn right_exact() {
    // const FILE: &str = r#"R50"#;

    // let res = super::part_1(FILE);
    // assert_eq!(res, 1);
    // }
}
