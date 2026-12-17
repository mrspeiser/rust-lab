mod events;
mod structures;
use events::ledger_actions;
use structures::ledger::Ledger;
use structures::ledger::Entry;

fn main() {
    let mut ledger = ledger_actions::create_ledger();
    ledger_actions::add_entry(&mut ledger, String::from("income: 1000"));
    ledger_actions::add_entry(&mut ledger, String::from("expense: 500"));
    ledger_actions::add_entry(&mut ledger, String::from("income: 2000"));
    ledger_actions::add_entry(&mut ledger, String::from("expense: 1000"));
    ledger_actions::add_entry(&mut ledger, String::from("income: 3000"));
    ledger_actions::add_entry(&mut ledger, String::from("expense: 1500"));
    ledger_actions::add_entry(&mut ledger, String::from("income: 4000"));
    ledger_actions::add_entry(&mut ledger, String::from("expense: 2000"));
    println!("Ledger: {:?}", ledger);
}
