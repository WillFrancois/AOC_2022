use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn main() {
    let mut input : String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let word_iter = input.split("\n");

    let mut acc = 0;
    let mut max = 0;

    for mut num in word_iter {
        num = num.trim();

        if num == "" {
            if acc > max {
                max = acc;
            }
            acc = 0;
        } else {
            acc = acc + num.parse::<i32>().unwrap();
        }
    }
    println!("{}", max);
}
