#[derive(Debug, Clone)]
pub struct Monkey {
    pub items: Vec<i32>,
    pub operation: (char, i32),
    pub test: i32,
    pub true_mon: i32,
    pub false_mon: i32,
    pub total_inspections: i32,
}

impl Monkey {
    pub fn add_items(&mut self, value: i32) {
        self.items.push(value);
    }
    pub fn set_operation(&mut self, oper: char, value: i32) {
        self.operation = (oper, value);
    }
    pub fn set_test_value(&mut self, value: i32) {
        self.test = value;
    }
    pub fn set_true_mon(&mut self, value: i32) {
        self.true_mon = value;
    }
    pub fn set_false_mon(&mut self, value: i32) {
        self.false_mon = value;
    }
}
