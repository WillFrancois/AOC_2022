use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn main() {
    let mut input : String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut input_iter = input.split("\n");
    let mut self_score = 0;
    loop{
        let round = input_iter.next();
        if round == None{
            break;
        }
        let round_other= round.unwrap().chars().nth(0).unwrap();
        let round_self = round.unwrap().chars().nth(2).unwrap();
        
        //find point values
        if round_self == 'X'{
            self_score = self_score + 1;
            if round_other == 'A'{
                self_score = self_score + 3;
            }
            else if round_other == 'C'{
                self_score = self_score + 6;
            }
        }
        else if round_self == 'Y'{
            self_score = self_score + 2;
            if round_other == 'B'{
                self_score = self_score + 3;
            }
            else if round_other == 'A'{
                self_score = self_score + 6;
            }
        }
        else{
            self_score = self_score + 3;
            if round_other == 'B'{
                self_score = self_score + 6;
            }
            else if round_other == 'C'{
                self_score = self_score + 3;
            }
        }
    }
    println!("{}", self_score)
}
