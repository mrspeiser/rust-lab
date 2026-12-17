#[derive(Debug)]
pub struct Entry {
    pub label: String,
    pub value: i32,
}

#[derive(Debug)]
pub struct Ledger {
    pub list: Vec<Entry>
}
