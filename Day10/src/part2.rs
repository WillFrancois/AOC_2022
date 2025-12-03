use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn create_sprite_vector(cur_reg_val: i32) -> Vec<&'static str> {
    let mut ret_vec: Vec<&str> = vec![];
    for i in 0..40 {
        if i == cur_reg_val - 1 || i == cur_reg_val || i == cur_reg_val + 1 {
            ret_vec.push("#");
        } else {
            ret_vec.push(".");
        }
    }

    return ret_vec;
}

fn check_draw(
    sprite_loc_vec: &Vec<&str>,
    screen_vec: &mut Vec<Vec<&str>>,
    line_number: &mut usize,
) {
    if screen_vec[*line_number].len() == 40 {
        println!("{:?}", screen_vec[*line_number]);
        screen_vec.push(vec![]);
        *line_number += 1;
    }
    if sprite_loc_vec[screen_vec[*line_number].len()] == "#" {
        screen_vec[*line_number].push("#");
    } else {
        screen_vec[*line_number].push(".");
    }
}

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut cycle = 1;
    let mut cpu_register_x: i32 = 1;
    let mut line_number = 0;
    let mut sprite_vector: Vec<&str> = vec![];
    let mut screen_vector: Vec<Vec<&str>> = vec![vec![]];

    sprite_vector = create_sprite_vector(cpu_register_x);

    for command in input.lines() {
        let instruction: Vec<String> = command.split_whitespace().map(str::to_string).collect();
        if instruction[0] == "noop" {
            check_draw(&sprite_vector, &mut screen_vector, &mut line_number);
            cycle += 1;
        }
        if instruction[0] == "addx" {
            check_draw(&sprite_vector, &mut screen_vector, &mut line_number);
            cycle += 1;
            check_draw(&sprite_vector, &mut screen_vector, &mut line_number);
            cpu_register_x += instruction[1].parse::<i32>().expect("closing");
            sprite_vector.clear();
            sprite_vector = create_sprite_vector(cpu_register_x);
            cycle += 1;
        }
    }
    println!("{:?}", screen_vector[line_number]);
}
