#[derive(Debug, Clone)]
pub struct Monkey {
    pub items: Vec<i128>,
    pub operation: (char, i128),
    pub test: i128,
    pub true_mon: i128,
    pub false_mon: i128,
    pub total_inspections: i128,
}

impl Monkey {
    pub fn add_items(&mut self, value: i128) {
        self.items.push(value);
    }
    pub fn set_operation(&mut self, oper: char, value: i128) {
        self.operation = (oper, value);
    }
    pub fn set_test_value(&mut self, value: i128) {
        self.test = value;
    }
    pub fn set_true_mon(&mut self, value: i128) {
        self.true_mon = value;
    }
    pub fn set_false_mon(&mut self, value: i128) {
        self.false_mon = value;
    }
}
