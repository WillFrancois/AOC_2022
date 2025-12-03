use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

mod MonkeyPart2;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut current_monkey: MonkeyPart2::Monkey = MonkeyPart2::Monkey {
        items: vec![],
        operation: ('.', 0),
        test: 0,
        true_mon: 0,
        false_mon: 0,
        total_inspections: 0,
    };
    let mut monkey_collection: Vec<MonkeyPart2::Monkey> = vec![];

    for i in input.split("\n") {
        let line_vec = i.split_ascii_whitespace().collect::<Vec<&str>>();
        println!("{line_vec:?}");

        //Begin parse

        //Test for empty line
        if line_vec.len() > 0 {
            //Find items monkey holds
            if line_vec[1] == "items:" {
                for i in line_vec[2..line_vec.len()].iter() {
                    let item = i.replace(",", "");
                    let item_num = item.parse::<i128>().unwrap();

                    current_monkey.add_items(item_num);
                }
            }
            //Set operation for each monkey
            if line_vec[0] == "Operation:" {
                let mut end_val = 0;
                if line_vec[5].len() > 2 {
                    end_val = -1;
                } else {
                    end_val = line_vec[5].parse::<i128>().unwrap();
                }
                current_monkey.set_operation(line_vec[4].chars().nth(0).unwrap(), end_val);
            }
            //Set test value for monkey
            if line_vec[0] == "Test:" {
                current_monkey.set_test_value(line_vec[3].parse::<i128>().unwrap());
            }
            //Set truth monkey
            if line_vec[1] == "true:" {
                current_monkey.set_true_mon(line_vec[5].parse::<i128>().unwrap());
            }
            //Set false monkey
            if line_vec[1] == "false:" {
                current_monkey.set_false_mon(line_vec[5].parse::<i128>().unwrap());
            }
            //Create and set monkeys in vector
            if line_vec[0] == "Monkey" && line_vec[1] != "0:" {
                monkey_collection.push(current_monkey);
                current_monkey = MonkeyPart2::Monkey {
                    items: vec![],
                    operation: ('.', 0),
                    test: 0,
                    true_mon: 0,
                    false_mon: 0,
                    total_inspections: 0,
                };
            };
        }
    }

    monkey_collection.push(current_monkey);
    //Begin logic for monkey madness
    for _ in 0..10000 {
        for i in 0..monkey_collection.len() {
            while monkey_collection[i].items.len() > 0 {
                //Initialize variables
                let mut item_value = monkey_collection[i].items.remove(0);
                let mut mult_value = monkey_collection[i].operation.1;
                //Set for old values
                if mult_value == -1 {
                    mult_value = item_value;
                }
                //Get updated item values
                match monkey_collection[i].operation.0 {
                    '*' => item_value = item_value * mult_value,
                    '+' => item_value = item_value + mult_value,
                    _ => panic!("Unanticipated operation!"),
                }
                //Modify worry score for non-break
                let lcm: i128 = monkey_collection.iter().map(|x| x.test).product();

                if item_value % monkey_collection[i].test == 0 {
                    item_value %= lcm;
                    let monkey_number = monkey_collection[i].true_mon as usize;
                    monkey_collection[monkey_number].items.push(item_value);
                } else {
                    let monkey_number = monkey_collection[i].false_mon as usize;
                    monkey_collection[monkey_number].items.push(item_value);
                }
                monkey_collection[i].total_inspections += 1;
            }
        }
    }

    let mut max_vec: Vec<i128> = vec![];
    for i in monkey_collection {
        max_vec.push(i.total_inspections);
    }

    max_vec.sort();
    max_vec.reverse();
    println!("{}", max_vec[0] * max_vec[1]);
}
