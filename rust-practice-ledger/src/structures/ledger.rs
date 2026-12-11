struct Entry {
    label: String,
    value: i32,
}

struct Ledger {
    list: Vec<&Entry>
}
