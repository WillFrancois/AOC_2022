use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct Tree {
    pub height: u32,
    pub up: Option<Rc<RefCell<Tree>>>,
    pub right: Option<Rc<RefCell<Tree>>>,
    pub down: Option<Rc<RefCell<Tree>>>,
    pub left: Option<Rc<RefCell<Tree>>>,
    pub visible: bool,
}

impl Tree {
    pub fn traverse_up(&self, threshold: u32) -> bool {
        if self.up.is_none() {
            return true;
        } else if self.up.as_ref().unwrap().borrow().height >= threshold {
            return false;
        } else {
            return self.up.as_ref().unwrap().borrow().traverse_up(threshold);
        }
    }
    pub fn traverse_down(&self, threshold: u32) -> bool {
        if self.down.is_none() {
            return true;
        } else if self.down.as_ref().unwrap().borrow().height >= threshold {
            return false;
        } else {
            return self
                .down
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_down(threshold);
        }
    }
    pub fn traverse_left(&self, threshold: u32) -> bool {
        if self.left.is_none() {
            return true;
        } else if self.left.as_ref().unwrap().borrow().height >= threshold {
            return false;
        } else {
            return self
                .left
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_left(threshold);
        }
    }
    pub fn traverse_right(&self, threshold: u32) -> bool {
        if self.right.is_none() {
            return true;
        } else if self.right.as_ref().unwrap().borrow().height >= threshold {
            return false;
        } else {
            return self
                .right
                .as_ref()
                .unwrap()
                .borrow()
                .traverse_right(threshold);
        }
    }
}
