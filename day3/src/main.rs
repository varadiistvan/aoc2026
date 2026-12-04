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
    let matrix = file
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut acc = 0;

    let width = matrix.len();
    let height = matrix[0].len();
    for col_idx in 0..(width - 1) {
        for row_idx in 0..(height - 1) {
            if matrix[col_idx][row_idx] != '#' {
                continue;
            }

            for other_col in (col_idx + 1)..matrix.len() {
                if matrix[other_col][row_idx] != '#' {
                    continue;
                }
                let side_len = other_col - col_idx;
                let candidate_row = row_idx + side_len;
                if candidate_row >= height {
                    continue;
                }

                if matrix[col_idx][candidate_row] == '#' && matrix[other_col][candidate_row] == '#'
                {
                    acc += 1
                }
            }
        }
    }

    acc
}

fn part_2(file: &str) -> usize {
    let matrix = file
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut acc = 0;

    let width = matrix.len() as isize;
    let height = matrix[0].len() as isize;
    for col_idx in 0isize..(width - 1) {
        for row_idx in 0isize..(height - 1) {
            if matrix[col_idx as usize][row_idx as usize] != '#' {
                continue;
            }

            for other_col in col_idx..matrix.len() as isize {
                for other_row in row_idx..matrix.len() as isize {
                    if col_idx == other_col && row_idx == other_row {
                        continue;
                    }

                    if matrix[other_col as usize][other_row as usize] != '#' {
                        continue;
                    }
                    let dist_1 = other_col - col_idx;
                    let dist_2 = other_row - row_idx;

                    let candidate_1 = (col_idx + dist_2, row_idx - dist_1);
                    let candidate_2 = (other_col + dist_2, other_row - dist_1);

                    if candidate_1.0 < col_idx
                        || candidate_1.0 >= width
                        || candidate_1.1 < 0
                        || candidate_1.1 >= height
                        || candidate_2.0 < col_idx
                        || candidate_2.0 >= width
                        || candidate_2.1 < 0
                        || candidate_2.1 >= height
                        || (candidate_1.0 == col_idx && candidate_1.1 < row_idx)
                        || (candidate_2.0 == col_idx && candidate_2.1 < row_idx)
                    {
                        continue;
                    }

                    if matrix[candidate_1.0 as usize][candidate_1.1 as usize] == '#'
                        && matrix[candidate_2.0 as usize][candidate_2.1 as usize] == '#'
                    {
                        acc += 1
                    }
                }
            }
        }
    }

    acc
}

mod test {
    use crate::part_2;

    #[test]
    fn ex_1() {
        let ones = [
            r##".#...
....#
.....
#....
...#.
"##,
            r##"..#..
.....
#...#
.....
..#.."##,
            r##"....#..
.......
#......
.......
......#
.......
..#....
"##,
        ];

        for one in ones {
            println!("{one}");
            assert_eq!(super::part_2(one), 1);
        }
    }
    #[test]
    fn ex_2() {
        let sixes = [
            r##"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"##,
            r##"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."##,
        ];

        for six in sixes {
            println!("{six}");
            assert_eq!(super::part_2(six), 6);
        }
    }

    #[test]
    fn ex_3() {
        let five = r##"#.###
.##.#
##.##
.#.#.
.##.#"##;

        assert_eq!(part_2(five), 5);
    }

    #[test]
    fn ex_4() {
        let oneninesix = r##"#######
#######
#######
#######
#######
#######
#######"##;

        assert_eq!(part_2(oneninesix), 196);
    }
}
