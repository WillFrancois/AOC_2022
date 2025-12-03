use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

mod commands;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut working_directory : &mut Box<commands::Folder> = &mut Box::new(commands::Folder::new(None));

    //parse commands
    for line in input.lines() {
        let mut set_dir_name = false;
        let mut set_file_name = false;
        let mut last_file_size = 0;

        for word in line.split_ascii_whitespace() {
            if set_file_name == true{
                working_directory.files.push(commands::File {name : word.to_string(), size: last_file_size});
            }
            else if !word.parse::<u32>().is_err(){
                working_directory.add_folder_size(word.parse::<u32>().unwrap());
                last_file_size = word.parse::<u32>().unwrap();
                set_file_name = true;
            }
            else if word == "cd"{
                let mut new_dir : Box<commands::Folder> = Box::new(commands::Folder::new(Some(*working_directory)));
                working_directory.children.push(new_dir);
                working_directory = &mut *working_directory.children.last().unwrap();
            }
        }
    }

    println!("{:?}", working_directory);
}
