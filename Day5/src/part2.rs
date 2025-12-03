use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut input_iter = input.lines();

    let mut crane: Vec<Vec<char>> = vec![];
    for _ in 0..9 {
        crane.push(vec![]);
    }

    //Get crates into vectors

    let mut crates = input_iter.next().unwrap().chars();

    loop {
        let mut position = crates.nth(1).unwrap();

        if position == '1' {
            break;
        }

        if position.is_alphabetic() {
            println!("{}", position);
            crane[0].push(position);
        }

        for i in 0..8 {
            position = crates.nth(3).unwrap();
            if position.is_alphabetic() {
                println!("{}", position);
                crane[i + 1].push(position);
            }
        }
        crates = input_iter.next().unwrap().chars();
    }

    for i in 0..9 {
        crane[i].reverse();
    }
    println!("{:?}", crane);

    //Parse instructions

    let mut instruction = input_iter.nth(1);

    while instruction != None {
        let mut instruction_set = instruction.unwrap().split(' ');

        let amount: u32 = instruction_set.nth(1).unwrap().parse::<u32>().unwrap();
        let position_from: usize = instruction_set.nth(1).unwrap().parse::<u32>().unwrap() as usize;
        let position_to: usize = instruction_set.nth(1).unwrap().parse::<u32>().unwrap() as usize;

        println!("{}, {}, {}", amount, position_from, position_to);

        let mut value_popped = vec![];

        for _ in 0..amount {
            value_popped.push(crane[position_from - 1].pop().unwrap());
        }

        value_popped.reverse();

        for i in value_popped {
            crane[position_to - 1].push(i);
        }

        instruction = input_iter.next();
    }

    println!("{:?}", crane);

    // Pop to receive values from top of stack
    for i in 0..9 {
        println!("{}", crane[i].pop().unwrap());
    }
}
