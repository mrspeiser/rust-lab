use structures::ledger::Entry;
use structures::ledger::Ledger;

pub parse_entry(new_entry: &str) -> Entry {
    if !new_entry.contains(":"){
        Err("New entry must contain ':'")
    }

    let split = new_entry.split(":");
    
}

pub fn get_entry(ledger: &Ledger, index: usize) -> Entry {
    ledger.list.get(index).ok()
}

pub fn add_entry(ledger: &mut Ledger, entry: String) {
    ledger.list.push(entry);
}

pub fn remove_last_entry(ledger: &mut Ledger){
    ledger.list.pop()
}

pub fn remove_first_entry(ledger: &mut Ledger){
    ledger.list.remove(0)
}

pub fn remove_index_entry(ledger: &mut Ledger, index: usize){
    ledger.list.remove(index)
}
