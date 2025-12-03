use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn convert_to_binary(sections: String) -> usize {
    let tasks = sections.lines();
    let mut mask1 = 0;
    let mut mask2 = 0;
    let mut acc = 0;

    //Extract necessary info for bit mask
    for line in tasks {
        let mut listed_sections = line.split(",");
        let mut elf_duty = listed_sections.next();
        let mut bounds = elf_duty.unwrap().split("-");

        //Begin logic for parsing input
        let mut lower_bound = bounds.next().unwrap().parse::<i32>().unwrap();
        let mut upper_bound = bounds.next().unwrap().parse::<i32>().unwrap();
        for i in lower_bound..upper_bound + 1{
            mask1 = mask1 + (1_u128 << i);
        }

        elf_duty = listed_sections.next();
        bounds = elf_duty.unwrap().split("-");

        lower_bound = bounds.next().unwrap().parse::<i32>().unwrap();
        upper_bound = bounds.next().unwrap().parse::<i32>().unwrap();
        for i in lower_bound..upper_bound + 1{
            mask2 = mask2 + (1_u128 << i);
        }


        let result = mask1 & mask2;
        if result == mask1 || result == mask2 {
            // println!("worked");
            acc = acc + 1;
        }
        mask1 = 0;
        mask2 = 0;
    }

    return acc;
}

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    println!("{}", convert_to_binary(input));
}
