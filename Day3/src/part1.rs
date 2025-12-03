use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::collections::HashSet;

fn parse_bags(input: &String) -> Vec<char> {
    let mut collection: HashSet<char> = HashSet::new();
    let mut return_vec = vec![];

    for i in input.lines() {
        let items = i.chars().enumerate();
        for j in items {
            if (j.0 + 1) <= (i.len() / 2) {
                collection.insert(j.1);
            } else {
                if collection.get(&j.1) != None {
                    return_vec.push(j.1);
                    collection.clear();
                    break;
                }
            }
        }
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
