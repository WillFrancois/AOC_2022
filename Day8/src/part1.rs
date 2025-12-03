use std::cell::RefCell;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use std::rc::Rc;

use crate::TreeGraph::Tree;

mod TreeGraph;

fn main() {
    let mut input: String = "".to_string();
    let path = Path::new("src/input.txt");
    let mut file = File::open(&path).unwrap();
    file.read_to_string(&mut input).unwrap();

    let mut TreeGraph: Vec<Vec<Rc<RefCell<TreeGraph::Tree>>>> = vec![];

    for i in input.lines() {
        let mut new_row: Vec<Rc<RefCell<TreeGraph::Tree>>> = vec![];

        for c in i.chars() {
            let new_tree = Rc::new(RefCell::new(TreeGraph::Tree {
                height: c.to_digit(10).unwrap(),
                up: None,
                right: None,
                down: None,
                left: None,
                visible: true,
            }));
            // println!("{:?}", c);
            new_row.push(new_tree);
        }
        TreeGraph.push(new_row);
    }

    let mut x_coord = 0;
    let mut y_coord = 0;

    // println!("{:?}", TreeGraph.len());

    while y_coord < TreeGraph.len() {
        let tree = &TreeGraph[y_coord][x_coord];
        if x_coord > 0 {
            tree.borrow_mut().left = Some(Rc::clone(&TreeGraph[y_coord][x_coord - 1]));
            if y_coord == 3 && x_coord == 1 {
                // println!("{}", tree.borrow().left.as_ref().unwrap().borrow().height);
            }
        }
        if x_coord < TreeGraph[y_coord].len() - 1 {
            tree.borrow_mut().right = Some(Rc::clone(&TreeGraph[y_coord][x_coord + 1]));
        }
        if y_coord > 0 {
            tree.borrow_mut().up = Some(Rc::clone(&TreeGraph[y_coord - 1][x_coord]));
        }
        if y_coord < TreeGraph.len() - 1 {
            tree.borrow_mut().down = Some(Rc::clone(&TreeGraph[y_coord + 1][x_coord]));
        }

        if x_coord < TreeGraph[y_coord].len() - 1 {
            x_coord = x_coord + 1;
        } else {
            // println!("{}, {}", x_coord, y_coord);
            x_coord = 0;
            y_coord = y_coord + 1;
        }
    }

    y_coord = 1;
    x_coord = 1;

    while y_coord < TreeGraph.len() - 1 {
        while x_coord < TreeGraph[y_coord].len() - 1 {
            println!("{y_coord}, {x_coord}");
            if TreeGraph[y_coord][x_coord]
                .borrow()
                .traverse_up(TreeGraph[y_coord][x_coord].borrow().height)
                == false
                && TreeGraph[y_coord][x_coord]
                    .borrow()
                    .traverse_down(TreeGraph[y_coord][x_coord].borrow().height)
                    == false
                && TreeGraph[y_coord][x_coord]
                    .borrow()
                    .traverse_left(TreeGraph[y_coord][x_coord].borrow().height)
                    == false
                && TreeGraph[y_coord][x_coord]
                    .borrow()
                    .traverse_right(TreeGraph[y_coord][x_coord].borrow().height)
                    == false
            {
                TreeGraph[y_coord][x_coord].borrow_mut().visible = false;
            }
            println!("{}", TreeGraph[y_coord][x_coord].borrow().visible);
            x_coord += 1;
        }
        x_coord = 1;
        y_coord += 1;
    }

    // println!(
    //     "{}",
    //     TreeGraph[2][3]
    //         .borrow()
    //         .left
    //         .as_ref()
    //         .unwrap()
    //         .borrow()
    //         .visible
    // );

    let mut total_visible = 0;

    for row in TreeGraph.iter() {
        for tree in row.iter() {
            if tree.borrow().visible == true {
                total_visible += 1;
            }
        }
    }

    println!("{total_visible}");
}
