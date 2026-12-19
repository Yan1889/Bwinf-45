use std::{collections::HashMap, fs::read_to_string, iter::repeat_n};

use itertools::Itertools;

fn main() {
    for filename in [
        "input/kreuz0a.txt",
        "input/kreuz0b.txt",
        "input/kreuz01.txt",
        "input/kreuz02.txt",
        "input/kreuz03.txt",
        "input/kreuz04.txt",
        "input/kreuz05.txt",
        "input/kreuz06.txt",
    ] {
        solve(filename);
    }
}

fn solve(filename: &str) {
    println!("--- {filename} ---");
    let board = read_board(filename);
    let mut map = HashMap::new();
    for w in read_words() {
        for l in [true, false] {
            for r in [true, false] {
                map.insert((l.then_some(w[0]), w[1], w[2], r.then_some(w[3])), w);
            }
        }
    }

    let mut sol = false;

    // ~11 million options (2^4 * 29^4)
    'outer: for center_flip in 0..16 {
        // center flips
        let mut flips = [[false; 4]; 4];
        for i in 0..4 {
            flips[1 + i % 2][1 + i / 2] = (center_flip >> i) & 1 == 1;
        }

        for center_chars in
            repeat_n(('A'..='Z').chain(['Ä', 'Ö', 'Ü']), 4).multi_cartesian_product()
        {
            let mut centers = [['-'; 4]; 4];
            for i in 0..4 {
                centers[1 + i % 2][1 + i / 2] = center_chars[i];
            }

            let get_center_cell = |i: usize, j: usize, row: bool| {
                if board[i][j].is_none() || flips[i][j] == row {
                    centers[i][j]
                } else {
                    board[i][j].unwrap()
                }
            };

            if [
                (
                    board[1][0],
                    get_center_cell(1, 1, true),
                    get_center_cell(1, 2, true),
                    board[1][3],
                ),
                (
                    board[2][0],
                    get_center_cell(2, 1, true),
                    get_center_cell(2, 2, true),
                    board[2][3],
                ),
                (
                    board[0][1],
                    get_center_cell(1, 1, false),
                    get_center_cell(2, 1, false),
                    board[3][1],
                ),
                (
                    board[0][2],
                    get_center_cell(1, 2, false),
                    get_center_cell(2, 2, false),
                    board[3][2],
                ),
            ]
            .iter()
            .all(|x| map.contains_key(x))
            {
                // success :)
                // print board
                sol = true;
                println!("|---|---|---|---|");
                for i in 0..4 {
                    for j in 0..4 {
                        if [(0, 0), (0, 3), (3, 0), (3, 3)].contains(&(i, j)) {
                            // corner
                            print!("|   ");
                            continue;
                        } else if [(1, 1), (1, 2), (2, 1), (2, 2)].contains(&(i, j)) {
                            // center
                            if board[i][j].is_none() {
                                print!("| {} ", centers[i][j]);
                            } else {
                                print!(
                                    "|{}/{}",
                                    get_center_cell(i, j, true),
                                    get_center_cell(i, j, false)
                                );
                            }
                        } else if i == 1 || i == 2 {
                            let w = map[&(
                                board[i][0],
                                get_center_cell(i, 1, true),
                                get_center_cell(i, 2, true),
                                board[i][3],
                            )];
                            if board[i][j].is_none() {
                                print!("| {} ", w[j]);
                            } else {
                                print!("|{}/{}", w[j], w[j])
                            }
                        } else {
                            let w = map[&(
                                board[0][j],
                                get_center_cell(1, j, false),
                                get_center_cell(2, j, false),
                                board[3][j],
                            )];
                            if board[i][j].is_none() {
                                print!("| {} ", w[i]);
                            } else {
                                print!("|{}/{}", w[i], w[i])
                            }
                        }
                    }
                    println!("|\n|---|---|---|---|");
                }
                break 'outer;
            }
        }
    }
    if !sol {
        println!("No solution.");
    }
}
fn read_words() -> Vec<[char; 4]> {
    read_to_string("input/words.txt")
        .unwrap()
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>().try_into().unwrap())
        .collect()
}

fn read_board(filename: &str) -> [[Option<char>; 4]; 4] {
    let mut board = [[None; 4]; 4];
    for (i, l) in read_to_string(filename).unwrap().lines().enumerate() {
        for (j, c) in l.chars().enumerate() {
            if c != '.' && c != '#' {
                board[i][j] = Some(c);
            }
        }
    }
    board
}
