use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn verify_cycle(cycle_value: &i64, register_value: &i64, signal_tracker: &i32) -> i64 {
    println!("{}", *cycle_value as i32 + signal_tracker);
    if (*cycle_value as i32 + signal_tracker) % 40 == 0 {
        if *cycle_value as i32 + signal_tracker > 19 {
            return register_value * cycle_value;
        } else {
            return 0;
        }
    } else {
        return 0;
    }
}

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut cpu_register_x: i64 = 1;
    let mut cycle: i64 = 1;
    let mut signal_tracker: i32 = 20;
    let mut accum: i64 = 0;

    for command in input.lines() {
        let instruction: Vec<String> = command.split_whitespace().map(str::to_string).collect();
        if instruction[0] == "noop" {
            accum += verify_cycle(&cycle, &cpu_register_x, &signal_tracker);
            cycle += 1;
        }
        if instruction[0] == "addx" {
            accum += verify_cycle(&cycle, &cpu_register_x, &signal_tracker);
            cycle += 1;
            accum += verify_cycle(&cycle, &cpu_register_x, &signal_tracker);
            cpu_register_x += instruction[1].parse::<i64>().unwrap();
            cycle += 1;
        }
        println!("{cycle}: {accum}");
    }
}
