use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

use std::collections::VecDeque;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let input_iter = input.chars();

    let mut return_vec = VecDeque::new();

    let mut return_num = 0;

    for i in input_iter {
        return_num = return_num + 1;
        if return_vec.contains(&i) {
            loop {
                if return_vec.pop_front().unwrap() == i {
                    break;
                }
            }
        }
        return_vec.push_back(i);
        if return_vec.len() == 14 {
            println!("{:?} {}", return_vec, return_num);
            return;
        }
    }
}
