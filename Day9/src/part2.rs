use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::cmp;
use std::rc::Rc;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut head: (i32, i32) = (10000, 10000);
    let mut rope_vec: Vec<(i32, i32)> = vec![];
    let mut rope1: (i32, i32) = (10000, 10000);
    let mut rope2: (i32, i32) = (10000, 10000);
    let mut rope3: (i32, i32) = (10000, 10000);
    let mut rope4: (i32, i32) = (10000, 10000);
    let mut rope5: (i32, i32) = (10000, 10000);
    let mut rope6: (i32, i32) = (10000, 10000);
    let mut rope7: (i32, i32) = (10000, 10000);
    let mut rope8: (i32, i32) = (10000, 10000);
    let mut rope9: (i32, i32) = (10000, 10000);
    rope_vec.push(rope1);
    rope_vec.push(rope2);
    rope_vec.push(rope3);
    rope_vec.push(rope4);
    rope_vec.push(rope5);
    rope_vec.push(rope6);
    rope_vec.push(rope7);
    rope_vec.push(rope8);
    rope_vec.push(rope9);
    let mut return_vec: Vec<(i32, i32)> = vec![];

    for command in input.lines() {
        let command_dir = command.to_string().into_bytes()[0] as char;
        let mut command_amount: u32 = 0;
        if command.to_string().into_bytes().len() > 3 {
            command_amount = ((command.to_string().into_bytes()[2] as u32 - 48) * 10)
                + command.to_string().into_bytes()[3] as u32
                - 48;
        } else {
            command_amount = command.to_string().into_bytes()[2] as u32 - 48;
        }
        // println!("{command_amount}");
        // println!("\nnewline\n");

        move_head(
            &mut head,
            &mut rope_vec,
            &command_dir,
            command_amount,
            &mut return_vec,
        );
    }

    // println!("{rope_vec:?}");
    println!("{}", return_vec.len());
    // println!("{:?}", return_vec);
}

fn move_tail(
    head: &(i32, i32),
    tail: &mut (i32, i32),
    return_vector: &mut Vec<(i32, i32)>,
    save: &bool,
) {
    if (cmp::max(head.0.abs(), tail.0.abs()) - cmp::min(head.0.abs(), tail.0.abs()))
        + (cmp::max(head.1.abs(), tail.1.abs()) - cmp::min(head.1.abs(), tail.1.abs()))
        >= 3
    {
        // println!("diagonal move!");
        if head.0 > tail.0 {
            tail.0 += 1;
            if head.1 > tail.1 {
                tail.1 += 1;
            } else {
                tail.1 -= 1;
            }
        } else if head.0 < tail.0 {
            tail.0 -= 1;
            if head.1 > tail.1 {
                tail.1 += 1;
            } else {
                tail.1 -= 1;
            }
        }
    } else if cmp::max(head.0, tail.0) - cmp::min(head.0, tail.0) > 1 {
        if head.0 > tail.0 {
            tail.0 += 1;
        } else {
            tail.0 -= 1;
        }
    } else if cmp::max(head.1, tail.1) - cmp::min(head.1, tail.1) > 1 {
        if head.1 > tail.1 {
            tail.1 += 1;
        } else {
            tail.1 -= 1;
        }
    }
    if !return_vector.contains(&tail) && *save {
        return_vector.push((tail.0, tail.1));
    }
    // println!("head: {head:?}, tail: {tail:?}");
}

fn move_head(
    head: &mut (i32, i32),
    tail: &mut Vec<(i32, i32)>,
    dir: &char,
    amount: u32,
    return_vector: &mut Vec<(i32, i32)>,
) {
    match dir {
        'R' => {
            for _ in 0..amount {
                head.0 += 1;
                move_tail(head, &mut tail[0], return_vector, &false);
                for i in 1..tail.len() {
                    let mut new_head = tail[i - 1];
                    let mut new_tail = &mut tail[i];
                    let mut save = false;
                    if i == 8 {
                        save = true;
                    }

                    move_tail(&mut new_head, &mut new_tail, return_vector, &save);
                }
            }
        }
        'L' => {
            for _ in 0..amount {
                head.0 -= 1;
                move_tail(head, &mut tail[0], return_vector, &false);
                for i in 1..tail.len() {
                    let mut new_head = tail[i - 1];
                    let mut new_tail = &mut tail[i];
                    let mut save = false;
                    if i == 8 {
                        save = true;
                    }

                    move_tail(&mut new_head, &mut new_tail, return_vector, &save);
                }
            }
        }
        'U' => {
            for _ in 0..amount {
                head.1 += 1;
                move_tail(head, &mut tail[0], return_vector, &false);
                for i in 1..tail.len() {
                    let mut new_head = tail[i - 1];
                    let mut new_tail = &mut tail[i];
                    let mut save = false;
                    if i == 8 {
                        save = true;
                    }

                    move_tail(&mut new_head, &mut new_tail, return_vector, &save);
                }
            }
        }
        'D' => {
            for _ in 0..amount {
                head.1 -= 1;
                move_tail(head, &mut tail[0], return_vector, &false);
                for i in 1..tail.len() {
                    let mut new_head = tail[i - 1];
                    let mut new_tail = &mut tail[i];
                    let mut save = false;
                    if i == 8 {
                        save = true;
                    }

                    move_tail(&mut new_head, &mut new_tail, return_vector, &save);
                }
            }
        }
        _ => {
            panic!("Bad char!");
        }
    }
}
