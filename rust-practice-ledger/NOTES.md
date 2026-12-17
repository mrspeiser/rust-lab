# What I'm stuck on: Rust ownership in a small ledger

I'm learning Rust. I got through string and vector drills (`&str` vs `String`, `&[i32]` vs `&Vec<i32>`, `Copy`, `Option`). Then I started a separate binary, `rust-practice-ledger`, and the compiler errors stopped making sense as a group. I want another explanation of the mental model, not just a patch.

## The program

A ledger stores entries. Each entry has a label and an integer amount. Text such as `"income: 1000"` is parsed into an entry and pushed onto the ledger.

Modules:

- `src/main.rs` declares `mod events;` and `mod structures;`
- `src/events/mod.rs` contains `pub mod ledger_actions;`
- `src/structures/mod.rs` contains `pub mod ledger;`
- There is no `events.rs` next to `main.rs`. The module file is `src/events/mod.rs`.

From a nested file, `use structures::...` did not find the sibling module. `use crate::structures::ledger::Entry` did. `mod structures;` had to be written in `main.rs`. A directory is not a module until the crate root declares it.

## The model I couldn't hold onto

I first wrote:

```rust
pub struct Entry<'a> {
    pub label: String,
    pub value: &'a i32,
}

pub struct Ledger<'a> {
    pub list: Vec<&'a Entry>,
}
```

I was told this stores arrows, not the records themselves:

- `value: &'a i32` is the address of a number that some other variable owns.
- `list: Vec<&'a Entry>` is a list of addresses of entries that some other variable owns.
- `'a` is how long those other variables must stay alive.

`create_ledger` only does `Ledger { list: Vec::new() }`. It creates the list of arrows and nothing for the arrows to point at. That produced:

```text
error[E0106]: missing lifetime specifier
pub fn create_ledger() -> Ledger
= help: this function's return type contains a borrowed value,
        but there is no value for it to be borrowed from
```

The compiler suggested `Ledger<'static>` and adding `'a` in more places. I was told those suggestions keep the arrow design alive, and that a ledger which keeps its own records should own the data instead:

```rust
pub struct Entry {
    pub label: String,
    pub value: i32,
}

pub struct Ledger {
    pub list: Vec<Entry>,
}
```

What I understood: `create_ledger` creates a ledger and nothing else. What I did not understand, and still want explained slowly: why an empty list of references has nothing to borrow, why parsing `"income: 1000"` cannot fill `value: &i32`, and how that one decision caused errors in `get_entry`, `add_entry`, and `Ledger` at the same time.

The consistency I was given:

1. Text comes in (`&str`).
2. `parse_entry` builds an owned `Entry` (`String` label and `i32` value) or a `Result` error.
3. `add_entry` moves that `Entry` into `ledger.list`, so the ledger owns it.
4. `get_entry` only looks, so it returns `Option<&Entry>` borrowed from the ledger.
5. `&mut Ledger` means change the caller's ledger. `&Ledger` means read it.

## Errors after the structs owned their data

These were separate. Each function body produced a value the signature did not name.

`parse_entry` was declared `-> Entry` but returned `Err(...)` and `Ok(...)`, which are `Result`:

```text
expected struct `ledger::Entry`
found enum `Result<_, &str>`
```

`split` was used before anything created it (`cannot find value split`). `"income: 1000".split(":")` yields `"income"` and `" 1000"`. `parse` rejected the leading space:

```text
panicked at ledger_actions.rs: called `Result::unwrap()` on an `Err` value:
ParseIntError { kind: InvalidDigit }
```

`unwrap` turned that parse error into a crash. The fix that was suggested: `split[1].trim().parse()`, and return `Err("Invalid value: must be an integer")` instead of unwrapping. Current code does that with `match`.

`get_entry` called `.ok()` on `list.get(index)`. `get` already returns `Option<&Entry>`. `.ok()` is a `Result` method:

```text
error[E0599]: no method named `ok` found for enum `Option<T>`
```

The matching signature is `-> Option<&Entry>` and the body is `ledger.list.get(index)`.

`pop` and `remove` return the removed entry. The remove functions were declared to return `()`, and the missing semicolon made that entry the return value:

```text
expected `()`, found `Option<Entry>`
expected `()`, found `Entry`
```

A semicolon drops the value when the function is only supposed to change the list.

`println!("{:?}", ledger)` failed until both structs had `#[derive(Debug)]`:

```text
error[E0277]: `Ledger` doesn't implement `Debug`
```

## Current code

`ledger.rs` is the owned version with `Debug` on `Entry` and `Ledger`. `value` is an `i32`. `list` is a `Vec<Entry>`.

`parse_entry` returns `Result<Entry, &str>`, splits on `:`, trims, and uses `match` on `parse` instead of `unwrap`. `add_entry` takes a `String`, calls `parse_entry(&entry)`, and pushes the `Entry` on `Ok`. `get_entry` returns `Option<&Entry>`. The remove functions call `pop()` and `remove(...)` with semicolons.

`main` still imports `Ledger` and `Entry` and never names them. `get_entry` and the remove functions are never called. Those are warnings, not the thing I was stuck on.

## What I want help understanding

Please explain, with one concrete entry `"income: 1000"`, why `Vec<&Entry>` and `value: &i32` cannot be filled by `create_ledger` and `parse_entry`. Then show the same entry moving through parse, add, and get when `Ledger` owns `Vec<Entry>`. I want the reason the types have to match, not only the corrected signatures.
