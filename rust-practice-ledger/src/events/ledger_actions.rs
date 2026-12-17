use crate::structures::ledger::Entry;
use crate::structures::ledger::Ledger;

pub fn create_ledger() -> Ledger {
    Ledger { list: Vec::new() }
}

pub fn parse_entry(new_entry: &str) -> Result<Entry, &str> {
    if !new_entry.contains(":"){
        Err("New entry must contain ':'")
    } else {
        let split: Vec<&str> = new_entry.split(":").collect();
        let value: i32 = match split[1].trim().parse() {
            Ok(value) => value,
            Err(_) => return Err("Invalid value: must be an integer"),
        };
        Ok(Entry { label: split[0].to_string(), value: value })
    }
}

pub fn get_entry(ledger: &Ledger, index: usize) -> Option<&Entry> {
    ledger.list.get(index)
}

pub fn add_entry(ledger: &mut Ledger, entry: String) {
    if let Ok(entry) = parse_entry(&entry) {
        ledger.list.push(entry);
    } else {
        println!("Invalid entry");
    }
}

pub fn remove_last_entry(ledger: &mut Ledger){
    ledger.list.pop();
}

pub fn remove_first_entry(ledger: &mut Ledger){
    ledger.list.remove(0);
}

pub fn remove_index_entry(ledger: &mut Ledger, index: usize){
    ledger.list.remove(index);
}
