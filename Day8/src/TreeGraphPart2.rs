use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct Tree {
    pub height: u32,
    pub up: Option<Rc<RefCell<Tree>>>,
    pub right: Option<Rc<RefCell<Tree>>>,
    pub down: Option<Rc<RefCell<Tree>>>,
    pub left: Option<Rc<RefCell<Tree>>>,
}

impl Tree {
    pub fn traverse_up(&self, threshold: u32) -> u32 {
        if self.up.is_none() {
            return 0;
        } else if self.up.as_ref().unwrap().borrow().height >= threshold {
            return 1;
        } else {
            return 1 + self.up.as_ref().unwrap().borrow().traverse_up(threshold);
        }
    }
    pub fn traverse_down(&self, threshold: u32) -> u32 {
        if self.down.is_none() {
            return 0;
        } else if self.down.as_ref().unwrap().borrow().height >= threshold {
            return 1;
        } else {
            return 1 + self
                .down
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_down(threshold);
        }
    }
    pub fn traverse_left(&self, threshold: u32) -> u32 {
        if self.left.is_none() {
            return 0;
        } else if self.left.as_ref().unwrap().borrow().height >= threshold {
            return 1;
        } else {
            return 1 + self
                .left
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_left(threshold);
        }
    }
    pub fn traverse_right(&self, threshold: u32) -> u32 {
        if self.right.is_none() {
            return 0;
        } else if self.right.as_ref().unwrap().borrow().height >= threshold {
            return 1;
        } else {
            return 1 + self
                .right
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_right(threshold);
        }
    }
}
