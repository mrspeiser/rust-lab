# Rust Practice Roadmap

A sequential, hands-on workbook for `rust-practice`. The goal is language fluency: recall syntax, understand return types, and write small Rust functions independently. No solutions are included.

## How to use this roadmap

- Work from top to bottom, completing 3–5 exercises per session (60–90 minutes total).
- Add each function to the indicated existing file in `src/drills/`. Keep the supplied signature; write the body yourself. Do not scaffold every exercise at once.
- Import the function in `main.rs` and try each example with `assert_eq!` or `println!`. Prefer assertions so mistakes are obvious. Run `cargo run`.
- Attempt from memory first; then use rust-analyzer, compiler errors, and the standard library documentation. Avoid AI-generated solutions during practice.
- Check the box only after the examples pass. Repeat difficult exercises the next day and a week later without looking at your original code.
- For exercises involving a chain, first write intermediate variables and inspect their types; then rewrite as a chain.

Example workflow (using your already completed exercise):

```rust
mod drills;
use drills::strings::uppercase;

fn main() {
    assert_eq!(uppercase("hello"), "HELLO");
    assert_eq!(uppercase(""), "");
    println!("Exercise passed!");
}
```

Later, you can move assertions into `#[test]` functions and run `cargo test`. You do not need to change your module architecture or add dependencies for this roadmap.

## Progress map

| Stage | File in `src/drills/` | Exercises |
|---|---|---|
| 1 | `strings.rs` | 01–14 |
| 2 | `vectors.rs` | 15–24 |
| 3 | `hashmaps.rs` | 25–32 |
| 4 | `enums.rs` | 33–39 |
| 5 | `pattern_matching.rs` | 40–46 |
| 6 | `option.rs` | 47–54 |
| 7 | `result.rs` | 55–62 |
| 8 | `iterators.rs` | 63–72 |
| 9 | `closures.rs` | 73–78 |
| 10 | `method_chaining.rs` | 79–88 |

Some concepts appear before their dedicated stage. Use documentation as needed; the repetition is intentional. Examples use Rust notation except `→`, which means expected output. References to vectors in examples use ordinary array-like notation for readability.

## Stage 1 — Strings

**File:** `src/drills/strings.rs`  
**Goal:** Become comfortable with `String`, `&str`, UTF-8, common methods, and conversions. [String reference](https://doc.rust-lang.org/std/string/struct.String.html) · [str reference](https://doc.rust-lang.org/std/primitive.str.html)

- [x] **01. Uppercase**

  Completed: your existing `uppercase` function is working in `main()`.

  ```rust
  pub fn uppercase(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Convert text to uppercase.

  **Examples:** `"hello" → "HELLO"; "" → ""`

- [ ] **02. Lowercase**

  ```rust
  pub fn lowercase(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Convert text to lowercase.

  **Examples:** `"RuST" → "rust"`

- [ ] **03. Trim**

  ```rust
  pub fn trim_text(input: &str) -> &str {
      todo!()
  }
  ```

  **Task:** Remove leading and trailing whitespace without allocating a new string.

  **Examples:** `"  hello  " → "hello"`

- [ ] **04. Normalize**

  ```rust
  pub fn normalize(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Trim and lowercase the input.

  **Examples:** `"  HELLO World  " → "hello world"`

- [ ] **05. Contains**

  ```rust
  pub fn contains_text(input: &str, needle: &str) -> bool {
      todo!()
  }
  ```

  **Task:** Check whether the exact substring exists.

  **Examples:** `("Rust API", "API") → true; ("Rust", "rust") → false`

- [ ] **06. Replace**

  ```rust
  pub fn replace_text(input: &str, old: &str, new: &str) -> String {
      todo!()
  }
  ```

  **Task:** Replace all nonoverlapping occurrences.

  **Examples:** `("a-b-c", "-", "/") → "a/b/c"`

- [ ] **07. Append**

  ```rust
  pub fn append_text(input: &mut String, suffix: &str) {
      todo!()
  }
  ```

  **Task:** Modify the existing owned string in place.

  **Examples:** `String::from("hello") with " world" → "hello world"`

- [ ] **08. Byte and character counts**

  ```rust
  pub fn text_lengths(input: &str) -> (usize, usize) {
      todo!()
  }
  ```

  **Task:** Return (UTF-8 byte count, Unicode scalar value count).

  **Examples:** `"rust" → (4, 4); "é" → (2, 1)`

- [ ] **09. Split words**

  ```rust
  pub fn words(input: &str) -> Vec<&str> {
      todo!()
  }
  ```

  **Task:** Split on whitespace, ignoring empty segments.

  **Examples:** `"  hello   world " → ["hello", "world"]; "" → []`

- [ ] **10. Join words**

  ```rust
  pub fn join_words(words: &[&str], separator: &str) -> String {
      todo!()
  }
  ```

  **Task:** Join the words with the supplied separator.

  **Examples:** `(["a", "b", "c"], "-") → "a-b-c"`

- [ ] **11. Reverse**

  ```rust
  pub fn reverse(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Reverse Unicode scalar values, not bytes or grapheme clusters.

  **Examples:** `"hello" → "olleh"; "éa" → "aé"`

- [ ] **12. First character**

  ```rust
  pub fn first_char(input: &str) -> Option<char> {
      todo!()
  }
  ```

  **Task:** Return the first Unicode scalar value, if any.

  **Examples:** `"Rust" → Some('R'); "" → None`

- [ ] **13. Parse integer**

  ```rust
  pub fn parse_integer(input: &str) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Parse a base-10 signed integer; return None for invalid input or overflow. Do not trim.

  **Examples:** `"42" → Some(42); "abc" → None; " 2 " → None`

- [ ] **14. Format a label**

  ```rust
  pub fn format_label(name: &str, count: usize) -> String {
      todo!()
  }
  ```

  **Task:** Return a label in the exact format shown.

  **Examples:** `("Rust", 3) → "Rust: 3 exercises"`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 2 — Vectors

**File:** `src/drills/vectors.rs`

- [ ] **15. Create a vector**

  ```rust
  pub fn make_numbers() -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Return a vector with three integers in order.

  **Examples:** `() → [1, 2, 3]`

- [ ] **16. Push**

  ```rust
  pub fn append_number(numbers: &mut Vec<i32>, value: i32) {
      todo!()
  }
  ```

  **Task:** Append value in place.

  **Examples:** `[1, 2] with 3 → [1, 2, 3]`

- [ ] **17. Pop**

  ```rust
  pub fn pop_number(numbers: &mut Vec<i32>) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Remove and return the last value, if present.

  **Examples:** `[1, 2] → Some(2), vector becomes [1]; [] → None`

- [ ] **18. Safe indexing**

  ```rust
  pub fn get_number(numbers: &[i32], index: usize) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Return a copied value or None if out of bounds.

  **Examples:** `([4, 8], 1) → Some(8); ([4], 3) → None`

- [ ] **19. Insert**

  ```rust
  pub fn insert_front(numbers: &mut Vec<i32>, value: i32) {
      todo!()
  }
  ```

  **Task:** Insert at index zero.

  **Examples:** `[2, 3] with 1 → [1, 2, 3]`

- [ ] **20. Remove**

  ```rust
  pub fn remove_at(numbers: &mut Vec<i32>, index: usize) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Remove the requested element safely; preserve order.

  **Examples:** `[4, 5, 6] at 1 → Some(5), remaining [4, 6]; invalid index → None`

- [ ] **21. Sort**

  ```rust
  pub fn sorted(numbers: &[i32]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Return an ascending sorted copy without changing the input.

  **Examples:** `[3, 1, 2] → [1, 2, 3]`

- [ ] **22. Deduplicate**

  ```rust
  pub fn unique_sorted(numbers: &[i32]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Return unique values in ascending order.

  **Examples:** `[3, 1, 3, 2, 1] → [1, 2, 3]`

- [ ] **23. Even numbers**

  ```rust
  pub fn even_numbers(numbers: &[i32]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Return even numbers in their original order. Use a loop first.

  **Examples:** `[1, 2, -4, 3] → [2, -4]`

- [ ] **24. Combine**

  ```rust
  pub fn combine(left: &[i32], right: &[i32]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Return both sequences concatenated.

  **Examples:** `([1, 2], [3, 4]) → [1, 2, 3, 4]`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 3 — HashMaps

**File:** `src/drills/hashmaps.rs`

- [ ] **25. Create a map**

  ```rust
  pub fn make_scores() -> HashMap<String, i32> {
      todo!()
  }
  ```

  **Task:** Create a map with the specified entries. Import std::collections::HashMap.

  **Examples:** `"rust" → 10, "typescript" → 20`

- [ ] **26. Lookup**

  ```rust
  pub fn get_score(scores: &HashMap<String, i32>, name: &str) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Look up and copy a score.

  **Examples:** `{"rust": 10}, "rust" → Some(10); missing → None`

- [ ] **27. Insert or replace**

  ```rust
  pub fn set_score(scores: &mut HashMap<String, i32>, name: &str, value: i32) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Set the score and return the previous score if one exists.

  **Examples:** `{"rust": 10}, "rust", 20 → Some(10); new key → None`

- [ ] **28. Remove a key**

  ```rust
  pub fn remove_score(scores: &mut HashMap<String, i32>, name: &str) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Remove a key and return its old value.

  **Examples:** `{"rust": 10}, "rust" → Some(10), map becomes empty`

- [ ] **29. Default lookup**

  ```rust
  pub fn score_or_zero(scores: &HashMap<String, i32>, name: &str) -> i32 {
      todo!()
  }
  ```

  **Task:** Return the score, or zero if absent.

  **Examples:** `missing key → 0`

- [ ] **30. Character frequency**

  ```rust
  pub fn char_counts(input: &str) -> HashMap<char, usize> {
      todo!()
  }
  ```

  **Task:** Count each Unicode scalar value, including spaces.

  **Examples:** `"aba" → {'a': 2, 'b': 1}`

- [ ] **31. Word frequency**

  ```rust
  pub fn word_counts(input: &str) -> HashMap<String, usize> {
      todo!()
  }
  ```

  **Task:** Count whitespace-separated words, case-sensitive.

  **Examples:** `"rust rust go" → {"rust": 2, "go": 1}`

- [ ] **32. Group by length**

  ```rust
  pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
      todo!()
  }
  ```

  **Task:** Group words by byte length; preserve order inside groups.

  **Examples:** `["a", "bb", "c"] → {1: ["a", "c"], 2: ["bb"]}`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 4 — Enums

**File:** `src/drills/enums.rs`

- [ ] **33. Basic enum**

  ```rust
  pub fn default_status() -> Status {
      todo!()
  }
  ```

  **Task:** Declare public enum Status with Pending, Running, Complete. Return Pending.

  **Examples:** `() → Status::Pending`

- [ ] **34. Match a status**

  ```rust
  pub fn status_label(status: Status) -> &'static str {
      todo!()
  }
  ```

  **Task:** Return a label for each Status variant.

  **Examples:** `Pending → "pending"; Running → "running"; Complete → "complete"`

- [ ] **35. Tuple variants**

  ```rust
  pub fn error_message(outcome: Outcome) -> String {
      todo!()
  }
  ```

  **Task:** Declare public enum Outcome with Success(i32) and Failure(String). Return "Success: N" or "Failure: MESSAGE".

  **Examples:** `Failure("timeout".into()) → "Failure: timeout"; Success(7) → "Success: 7"`

- [ ] **36. Struct variants**

  ```rust
  pub fn event_label(event: Event) -> String {
      todo!()
  }
  ```

  **Task:** Declare public enum Event with Login { username: String } and Logout { username: String }. Format the action and username.

  **Examples:** `Login { username: "matt".into() } → "login: matt"`

- [ ] **37. Enum method**

  **Method signature:** `Method::as_str(&self) -> &'static str`

  **Task:** Declare public enum Method with Get, Post, Delete. Write a public instance method in an impl block.

  **Examples:** `Method::Get.as_str() → "GET"; Post → "POST"; Delete → "DELETE"`

- [ ] **38. Enum constructor**

  ```rust
  pub fn parse_method(input: &str) -> Option<Method> {
      todo!()
  }
  ```

  **Task:** Use the same Method enum. Recognize exact uppercase HTTP method names only.

  **Examples:** `"POST" → Some(Method::Post); "PATCH" → None`

- [ ] **39. State transition**

  ```rust
  pub fn advance(status: Status) -> Status {
      todo!()
  }
  ```

  **Task:** Pending becomes Running; Running becomes Complete; Complete stays Complete.

  **Examples:** `Pending → Running; Complete → Complete`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 5 — Pattern matching

**File:** `src/drills/pattern_matching.rs`

- [ ] **40. Integer match**

  ```rust
  pub fn http_category(code: u16) -> &'static str {
      todo!()
  }
  ```

  **Task:** Use match ranges for 200–299, 400–499, 500–599, and a fallback.

  **Examples:** `201 → "success"; 404 → "client error"; 503 → "server error"; 301 → "other"`

- [ ] **41. String match**

  ```rust
  pub fn command(input: &str) -> &'static str {
      todo!()
  }
  ```

  **Task:** Match exact commands start, stop, restart; return unknown otherwise.

  **Examples:** `"start" → "starting"; "stop" → "stopping"; "restart" → "restarting"; "x" → "unknown"`

- [ ] **42. Tuple destructuring**

  ```rust
  pub fn describe_point(point: (i32, i32)) -> &'static str {
      todo!()
  }
  ```

  **Task:** Use match: origin first, then x-axis (y=0), y-axis (x=0), otherwise other.

  **Examples:** `(0, 0) → "origin"; (2, 0) → "x-axis"; (0, 2) → "y-axis"; (1, 1) → "other"`

- [ ] **43. Match guard**

  ```rust
  pub fn number_kind(n: i32) -> &'static str {
      todo!()
  }
  ```

  **Task:** Use match with guards to distinguish negative, zero, positive.

  **Examples:** `-1 → "negative"; 0 → "zero"; 2 → "positive"`

- [ ] **44. If let**

  ```rust
  pub fn optional_label(value: Option<&str>) -> String {
      todo!()
  }
  ```

  **Task:** Use if let; return the contained text or "missing".

  **Examples:** `Some("rust") → "rust"; None → "missing"`

- [ ] **45. While let**

  ```rust
  pub fn drain_reverse(values: &mut Vec<i32>) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Use while let to pop values until the input is empty.

  **Examples:** `[1, 2, 3] → [3, 2, 1], input becomes []`

- [ ] **46. Slice patterns**

  ```rust
  pub fn slice_kind(values: &[i32]) -> &'static str {
      todo!()
  }
  ```

  **Task:** Use slice patterns to classify zero, one, two, or more elements.

  **Examples:** `[] → "empty"; [1] → "one"; [1, 2] → "two"; [1, 2, 3] → "many"`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 6 — Option

**File:** `src/drills/option.rs`

- [ ] **47. Construct an Option**

  ```rust
  pub fn positive(n: i32) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Return Some only for positive values.

  **Examples:** `3 → Some(3); 0 → None; -1 → None`

- [ ] **48. Match a fallback**

  ```rust
  pub fn or_zero_match(value: Option<i32>) -> i32 {
      todo!()
  }
  ```

  **Task:** Use match to extract a value or return 0.

  **Examples:** `Some(4) → 4; None → 0`

- [ ] **49. Method fallback**

  ```rust
  pub fn or_zero(value: Option<i32>) -> i32 {
      todo!()
  }
  ```

  **Task:** Repeat the previous behavior using an Option method instead of match.

  **Examples:** `Some(4) → 4; None → 0`

- [ ] **50. Lazy fallback**

  ```rust
  pub fn name_or_guest(value: Option<String>) -> String {
      todo!()
  }
  ```

  **Task:** Return the name, or construct an owned "guest" only if missing.

  **Examples:** `Some("Matt".into()) → "Matt"; None → "guest"`

- [ ] **51. Map an Option**

  ```rust
  pub fn optional_length(value: Option<&str>) -> Option<usize> {
      todo!()
  }
  ```

  **Task:** Transform the contained string to its byte length, preserving absence.

  **Examples:** `Some("rust") → Some(4); None → None`

- [ ] **52. Filter an Option**

  ```rust
  pub fn nonempty(value: Option<&str>) -> Option<&str> {
      todo!()
  }
  ```

  **Task:** Keep the contained string only if nonempty.

  **Examples:** `Some("") → None; Some("x") → Some("x"); None → None`

- [ ] **53. Chain optional lookups**

  ```rust
  pub fn first_letter(value: Option<&str>) -> Option<char> {
      todo!()
  }
  ```

  **Task:** Extract the first character without nesting Options.

  **Examples:** `Some("Rust") → Some('R'); Some("") → None; None → None`

- [ ] **54. Option to Result**

  ```rust
  pub fn require_name(value: Option<&str>) -> Result<&str, &'static str> {
      todo!()
  }
  ```

  **Task:** Convert a missing value into the error "missing name".

  **Examples:** `Some("Matt") → Ok("Matt"); None → Err("missing name")`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 7 — Result

**File:** `src/drills/result.rs`

- [ ] **55. Create a Result**

  ```rust
  pub fn validate_port(port: i32) -> Result<u16, &'static str> {
      todo!()
  }
  ```

  **Task:** Accept only 1 through 65535; otherwise return "invalid port".

  **Examples:** `8080 → Ok(8080); 0 → Err("invalid port"); 65536 → Err("invalid port")`

- [ ] **56. Parse with Result**

  ```rust
  pub fn parse_number(input: &str) -> Result<i32, std::num::ParseIntError> {
      todo!()
  }
  ```

  **Task:** Parse an integer, preserving the standard error.

  **Examples:** `"42" → Ok(42); "abc" → Err(...)`

- [ ] **57. Match a Result**

  ```rust
  pub fn parse_or_zero_match(input: &str) -> i32 {
      todo!()
  }
  ```

  **Task:** Handle both parse outcomes with match.

  **Examples:** `"7" → 7; "bad" → 0`

- [ ] **58. Unwrap and expect**

  ```rust
  pub fn trusted_number() -> i32 {
      todo!()
  }
  ```

  **Task:** Parse the known-valid literal "42" using unwrap; then rewrite using expect with context. In a separate temporary experiment, observe what happens with invalid input.

  **Examples:** `() → 42; invalid input panics in the temporary experiment`

- [ ] **59. Map success**

  ```rust
  pub fn double_parsed(input: &str) -> Result<i64, std::num::ParseIntError> {
      todo!()
  }
  ```

  **Task:** Parse as i32, then transform a success into twice its value as i64; preserve errors.

  **Examples:** `"21" → Ok(42); "bad" → Err(...)`

- [ ] **60. Map error**

  ```rust
  pub fn parse_friendly(input: &str) -> Result<i32, &'static str> {
      todo!()
  }
  ```

  **Task:** Replace any parse error with "invalid number".

  **Examples:** `"7" → Ok(7); "x" → Err("invalid number")`

- [ ] **61. Propagate with ?**

  ```rust
  pub fn sum_parsed(a: &str, b: &str) -> Result<i64, std::num::ParseIntError> {
      todo!()
  }
  ```

  **Task:** Parse both as i32, propagate errors with ?, then sum as i64.

  **Examples:** `("2", "3") → Ok(5); ("x", "3") → Err(...)`

- [ ] **62. Chain fallible operations**

  ```rust
  pub fn parse_port(input: &str) -> Result<u16, &'static str> {
      todo!()
  }
  ```

  **Task:** Parse as i32, map parse failures to "invalid number", then call validate_port. Practice and_then.

  **Examples:** `"8080" → Ok(8080); "0" → Err("invalid port"); "x" → Err("invalid number")`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 8 — Iterators

**File:** `src/drills/iterators.rs`

- [ ] **63. Count**

  ```rust
  pub fn count_values(values: &[i32]) -> usize {
      todo!()
  }
  ```

  **Task:** Count elements using an iterator.

  **Examples:** `[1, 2, 3] → 3; [] → 0`

- [ ] **64. Map**

  ```rust
  pub fn doubled(values: &[i32]) -> Vec<i64> {
      todo!()
  }
  ```

  **Task:** Use map and collect; double each value as i64.

  **Examples:** `[1, -2, 3] → [2, -4, 6]`

- [ ] **65. Filter**

  ```rust
  pub fn positive_values(values: &[i32]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Use filter and collect to keep positive values.

  **Examples:** `[-1, 0, 2, 3] → [2, 3]`

- [ ] **66. Find**

  ```rust
  pub fn first_even(values: &[i32]) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Return the first even number.

  **Examples:** `[1, 4, 2] → Some(4); [1, 3] → None`

- [ ] **67. Any and all**

  ```rust
  pub fn checks(values: &[i32]) -> (bool, bool) {
      todo!()
  }
  ```

  **Task:** Return (any negative, all positive).

  **Examples:** `[-1, 2] → (true, false); [] → (false, true)`

- [ ] **68. Enumerate**

  ```rust
  pub fn numbered(words: &[&str]) -> Vec<String> {
      todo!()
  }
  ```

  **Task:** Return numbered labels starting at 1.

  **Examples:** `["a", "b"] → ["1: a", "2: b"]`

- [ ] **69. Zip**

  ```rust
  pub fn pair_up(left: &[i32], right: &[i32]) -> Vec<(i32, i32)> {
      todo!()
  }
  ```

  **Task:** Pair corresponding elements, stopping at the shorter input.

  **Examples:** `([1, 2], [3]) → [(1, 3)]`

- [ ] **70. Fold**

  ```rust
  pub fn total(values: &[i32]) -> i64 {
      todo!()
  }
  ```

  **Task:** Use fold to sum values as i64; start at zero.

  **Examples:** `[1, -2, 4] → 3; [] → 0`

- [ ] **71. Filter map**

  ```rust
  pub fn valid_numbers(words: &[&str]) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Parse valid integers and skip invalid strings in one iterator pipeline.

  **Examples:** `["1", "x", "2"] → [1, 2]`

- [ ] **72. Flatten**

  ```rust
  pub fn flatten_groups(groups: Vec<Vec<i32>>) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Consume the nested vectors and flatten into one.

  **Examples:** `[[1, 2], [], [3]] → [1, 2, 3]`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 9 — Closures

**File:** `src/drills/closures.rs`

- [ ] **73. Basic closure**

  ```rust
  pub fn double(n: i32) -> i64 {
      todo!()
  }
  ```

  **Task:** Declare a local closure that doubles an i32 as i64; invoke it.

  **Examples:** `5 → 10`

- [ ] **74. Two arguments**

  ```rust
  pub fn add(a: i32, b: i32) -> i64 {
      todo!()
  }
  ```

  **Task:** Use a local closure taking two arguments; add as i64.

  **Examples:** `(2, 3) → 5`

- [ ] **75. Capture a value**

  ```rust
  pub fn above_threshold(values: &[i32], threshold: i32) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Use a closure that captures threshold to filter values.

  **Examples:** `([1, 4, 5], 3) → [4, 5]`

- [ ] **76. Mutable capture**

  ```rust
  pub fn count_calls() -> usize {
      todo!()
  }
  ```

  **Task:** Create a closure that increments a captured local counter, call it three times, then return the count.

  **Examples:** `() → 3`

- [ ] **77. Pass a closure**

  ```rust
  pub fn apply<F: Fn(i32) -> i32>(n: i32, f: F) -> i32 {
      todo!()
  }
  ```

  **Task:** Call the supplied closure with n.

  **Examples:** `apply(3, |x| x + 1) → 4`

- [ ] **78. Return a closure**

  ```rust
  pub fn make_adder(amount: i32) -> impl Fn(i32) -> i64 {
      todo!()
  }
  ```

  **Task:** Return a closure owning amount that adds it to an argument as i64.

  **Examples:** `make_adder(5)(3) → 8`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## Stage 10 — Method chaining

**File:** `src/drills/method_chaining.rs`

- [ ] **79. Trim and parse**

  ```rust
  pub fn clean_number(input: &str) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Trim whitespace, parse, and return None if invalid. First write intermediate variables, then a chain.

  **Examples:** `" 42 " → Some(42); " x " → None`

- [ ] **80. Normalize words**

  ```rust
  pub fn normalized_words(input: &str) -> Vec<String> {
      todo!()
  }
  ```

  **Task:** Split on whitespace, lowercase each word, collect.

  **Examples:** `"  HELLO Rust " → ["hello", "rust"]`

- [ ] **81. Remove whitespace**

  ```rust
  pub fn remove_whitespace(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Remove all Unicode whitespace, preserving all other scalar values.

  **Examples:** `"a b	 c" → "abc"`

- [ ] **82. Initials**

  ```rust
  pub fn initials(input: &str) -> String {
      todo!()
  }
  ```

  **Task:** Return uppercase first scalar value of every whitespace-separated word. Preserve uppercase expansions.

  **Examples:** `"Matthew Speiser" → "MS"; "" → ""`

- [ ] **83. Palindrome**

  ```rust
  pub fn is_palindrome(input: &str) -> bool {
      todo!()
  }
  ```

  **Task:** Ignore whitespace and case; compare Unicode scalar values. Punctuation remains significant.

  **Examples:** `"Never odd or even" → true; "rust" → false`

- [ ] **84. CSV numbers**

  ```rust
  pub fn csv_numbers(input: &str) -> Vec<i32> {
      todo!()
  }
  ```

  **Task:** Split by comma, trim each field, parse valid i32 values, discard invalid or empty fields.

  **Examples:** `"1, x, 2, , -3" → [1, 2, -3]`

- [ ] **85. Optional transformation**

  ```rust
  pub fn optional_normalized(value: Option<&str>) -> Option<String> {
      todo!()
  }
  ```

  **Task:** Trim, lowercase, and discard empty results.

  **Examples:** `Some(" Rust ") → Some("rust".into()); Some(" ") → None; None → None`

- [ ] **86. First valid number**

  ```rust
  pub fn first_valid(input: &str) -> Option<i32> {
      todo!()
  }
  ```

  **Task:** Split on whitespace and return the first successfully parsed i32.

  **Examples:** `"x 7 8" → Some(7); "x y" → None`

- [ ] **87. Strict CSV**

  ```rust
  pub fn strict_csv(input: &str) -> Result<Vec<i32>, std::num::ParseIntError> {
      todo!()
  }
  ```

  **Task:** Split on commas, trim, parse every field; fail if any field is invalid, including empty input.

  **Examples:** `"1, 2" → Ok(vec![1, 2]); "1,x" → Err(...); "" → Err(...)`

- [ ] **88. Word summary**

  ```rust
  pub fn word_summary(input: &str) -> Vec<(String, usize)> {
      todo!()
  }
  ```

  **Task:** Lowercase words, count frequencies, and return pairs sorted by descending frequency then ascending word for ties.

  **Examples:** `"Rust go rust AI" → [("rust", 2), ("ai", 1), ("go", 1)]`

**Checkpoint:** Reimplement two or three exercises from this stage without looking at your previous code. Explain the input and output types of any methods you use.

## After exercise 88

Repeat any exercises you could not complete without looking up a full implementation. Then combine the concepts in a small log analyzer: parse lines, represent log levels as an enum, count levels, filter invalid entries and return a sorted summary. Keep it in a separate project or module when you are ready.

Further topics (not required to finish this roadmap): structs and impl blocks, traits, generics, lifetimes, smart pointers, async Rust, and concurrency. Continue applying your language practice in `rust-actix-lab`.

## References

- [Rust standard library](https://doc.rust-lang.org/std/)
- [Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
- [Option](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Result](https://doc.rust-lang.org/std/result/enum.Result.html)
- [Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

## Personal review notes

| Exercise | What I forgot | Method or syntax to remember | Review date |
|---|---|---|---|
| | | | |
