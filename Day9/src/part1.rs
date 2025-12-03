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
    let mut tail: (i32, i32) = (10000, 10000);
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
        println!("{command_amount}");
        println!("\nnewline\n");

        move_head(
            &mut head,
            &mut tail,
            &command_dir,
            command_amount,
            &mut return_vec,
        );
    }

    println!("{}", return_vec.len());
}

fn move_tail(head: &mut (i32, i32), tail: &mut (i32, i32), return_vector: &mut Vec<(i32, i32)>) {
    if (cmp::max(head.0.abs(), tail.0.abs()) - cmp::min(head.0.abs(), tail.0.abs()))
        + (cmp::max(head.1.abs(), tail.1.abs()) - cmp::min(head.1.abs(), tail.1.abs()))
        >= 3
    {
        println!("diagonal move!");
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
    if !return_vector.contains(&tail) {
        return_vector.push((tail.0, tail.1));
    }
    println!("head: {head:?}, tail: {tail:?}");
}

fn move_head(
    head: &mut (i32, i32),
    tail: &mut (i32, i32),
    dir: &char,
    amount: u32,
    return_vector: &mut Vec<(i32, i32)>,
) {
    match dir {
        'R' => {
            for _ in 0..amount {
                head.0 += 1;
                move_tail(head, tail, return_vector);
            }
        }
        'L' => {
            for _ in 0..amount {
                head.0 -= 1;
                move_tail(head, tail, return_vector);
            }
        }
        'U' => {
            for _ in 0..amount {
                head.1 += 1;
                move_tail(head, tail, return_vector);
            }
        }
        'D' => {
            for _ in 0..amount {
                head.1 -= 1;
                move_tail(head, tail, return_vector);
            }
        }
        _ => {
            panic!("Bad char!");
        }
    }
}
