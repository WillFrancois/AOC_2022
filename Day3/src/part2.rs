use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::collections::HashMap;

fn parse_bags(input: &String) -> Vec<char> {
    let mut collection: HashMap<char, usize> = HashMap::new();
    let mut cur_vec: Vec<char> = vec![];
    let mut return_vec: Vec<char> = vec![];
    let mut loop_count = 1;

    for i in input.lines() {
        let items = i.chars();
        for j in items {
            if !cur_vec.contains(&j) {
                if !collection.contains_key(&j) {
                    collection.insert(j, 1);
                    cur_vec.push(j);
                } else {
                    collection.insert(j, collection.get(&j).unwrap() + 1);
                    cur_vec.push(j);
                }
            }
        }
        if loop_count == 3 {
            for (key, val) in collection.iter() {
                if *val == 3 {
                    return_vec.push(*key);
                }
            }
            loop_count = 0;
            collection.clear();
        }
        loop_count = loop_count + 1;
        cur_vec.clear();
    }
    return return_vec;
}

fn assign_value(parsed_bag: Vec<char>) -> usize {
    let mut acc = 0;

    for letter in parsed_bag {
        if letter.is_uppercase() {
            acc = acc + (letter as usize) - 38;
        } else {
            acc = acc + (letter as usize) - 96;
        }
    }
    return acc;
}

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let parsed_bag = parse_bags(&input);
    let assigned_value = assign_value(parsed_bag);
    println!("{:?}", assigned_value);

    // println!("{:?}", parse_bags(&input));
}
