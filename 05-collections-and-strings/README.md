# 📚 Module 05: Collections & Strings — Dynamic Data on the Heap

<div align="center">

[⬅️ Previous: 04 Structs & Enums](../04-structs-and-enums/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 06 Error Handling](../06-error-handling/README.md)

![Level: Beginner-Friendly](https://img.shields.io/badge/Level-Beginner--Friendly-4ecdc4?style=flat-square)
![Edition: 2021](https://img.shields.io/badge/Rust-Edition%202021-f74c00?style=flat-square)
![Runnable](https://img.shields.io/badge/Runnable-3%20Programs%20%2B%20Tests-success?style=flat-square)

</div>

---

## ☕ Zero-Code Everyday Analogy: Train Cars, Expandable Notebooks & Phonebooks

Imagine you are packing lunch using a **muffin tin with 6 slots**. Before you even bake, the metal tin forces a hard limit: it holds **6 muffins — never 5, never 7**. In Rust, a fixed-size array like `[i32; 6]` works just like that muffin tin. Its size is locked in stone when your program compiles, so it fits neatly on the fast **Stack**.

Real-world software rarely knows sizes ahead of time! You don't know whether a shopper will add 1 item or 50 items to their online cart, how long a user's bio will be, or how many students will enroll this semester. For data that **grows and shrinks while the program runs**, Rust gives you **Heap Collections** — smart containers whose small control handle sits on the Stack while their expandable storage lives on the **Heap**:

1. 🚂 **`Vec<T>` (Vector) — A Freight Train of Identical Cars:** You can start with zero cars, hitch new cargo cars onto the back (`push`), or unhook the last car (`pop`) whenever you want. Every car carries the same kind of cargo (`T`).
2. 📓 **`String` — An Expandable Multilingual Notebook:** Unlike a printed laminated card (`&str`) that you can only read, a `String` is your own ring-binder notebook. You can clip in new pages of English, Turkish, Japanese, or emoji text (`push_str`) at any time.
3. 🏨 **`HashMap<K, V>` — A Hotel Front-Desk Key Cabinet:** If a guest asks for `"Room 104"`, the receptionist does **not** knock on Rooms 1 through 103 searching one by one! A mathematical formula ("hash function") converts `"Room 104"` directly into a cabinet slot so you jump straight to the value in near-instant time.

```mermaid
flowchart LR
    Stack["🧭 Stack Handle (Pointer + Length + Capacity)"]
    Stack --> VecHeap["🚂 Vec of T (Ordered Train Cars on Heap)"]
    Stack --> StrHeap["📓 String (Valid UTF-8 Bytes on Heap)"]
    Stack --> MapHeap["🏨 HashMap of K to V (Instant Key-Value Slots)"]
```

> [!TIP]
> You use **95% of real-world Rust data structures** just by mastering these Big Three: `Vec<T>` for ordered lists, `String` for owned text, and `HashMap<K, V>` for instant lookups by key!

---

## 🌍 Coming from Python or JavaScript?

If you have seen Python (`list`, `str`, `dict`) or JavaScript (`Array`, `string`, `Map`/`Object`), Rust's collections will feel familiar — with **two superpower differences** that prevent bugs and make your code dramatically faster:

| Concept | Python | JavaScript | Rust | Key Rust Difference |
| :--- | :--- | :--- | :--- | :--- |
| **Growable List** | `list` (`[1, 2]`) | `Array` (`[1, 2]`) | `Vec<T>` (`vec![1, 2]`) | Every element has the **same type `T`** (stored side-by-side in RAM) |
| **Growable Text** | `str` (immutable) | `string` (UTF-16) | `String` (mutable UTF-8) | Cannot index `s[0]` by byte; guaranteed valid UTF-8 everywhere |
| **Dictionary / Map** | `dict` (`{"a": 1}`) | `Map` / `{}` | `HashMap<K, V>` | Ownership rules apply to keys and values; explicit `.entry()` API |

### 1️⃣ Why Must Every Item in `Vec<T>` Have the Same Type?

In Python, `["Alice", 42, True]` actually stores **three memory pointers** scattered across RAM, forcing the CPU to chase pointers and check types at runtime. A Rust `Vec<i32>` packs raw `i32` numbers **directly side-by-side** in one contiguous strip of memory — making loops blazingly fast!

*"Wait — what if I genuinely need mixed types in one list, like a spreadsheet row?"* Wrap them in an **`enum`**! Every `SpreadsheetCell` still has one predictable size, and Rust forces you to handle every case safely:

```rust
enum Cell {
    Int(i32),
    Float(f64),
    Text(String),
}

let row = vec![
    Cell::Text(String::from("Revenue")),
    Cell::Float(1499.95),
    Cell::Int(42),
];
```

### 2️⃣ Why Won't Rust Let You Write `my_string[0]`?

Beginners coming from Python (`"Hello"[0]`) or JS are often surprised that `my_string[0]` refuses to compile in Rust. Here is the eye-opening reason: **Rust strings are stored as UTF-8 bytes, and human characters do NOT all take 1 byte!**

Look at how the 3-character string `"Aş🦀"` is laid out inside memory (`7 bytes` total for `3 characters`):

| Human Character | Language / Symbol | UTF-8 Byte Values (Decimal) | Bytes Used | Byte Index Range |
| :---: | :--- | :--- | :---: | :---: |
| `'A'` | ASCII Latin A | `[65]` | **1 byte** | `0..1` |
| `'ş'` | Turkish s-cedilla | `[197, 159]` | **2 bytes** | `1..3` |
| `'🦀'` | Ferris the Crab Emoji | `[240, 159, 166, 128]` | **4 bytes** | `3..7` |

```mermaid
flowchart LR
    B0["Byte 0: 65 ('A')"] --> B1["Byte 1: 197 (half of 'ş')"]
    B1 --> B2["Byte 2: 159 (half of 'ş')"]
    B2 --> B3["Bytes 3..7: 240, 159, 166, 128 ('🦀')"]
```

If Rust allowed `word[1]`, returning raw byte `197` would give you **half of the letter `'ş'`** — corrupted garbage! And automatically counting characters from the start would turn `word[i]` into a slow hidden loop instead of an instant lookup. Instead, Rust asks you to say **which view** you want:
- `word.chars().nth(1)` ➡️ `Some('ş')` (walk by **Unicode characters**)
- `word.bytes().nth(1)` ➡️ `Some(197)` (walk by **raw UTF-8 bytes**)

---

## 🔬 Step-by-Step Line-by-Line Dissection

### Part A: `Vec<T>` — Creating, Updating, Reading & Looping

```rust
fn demo_vectors() {
    // 1. Empty vector with explicit type annotation, or `vec!` macro shorthand:
    let mut cart_prices: Vec<i32> = Vec::new();
    cart_prices.push(25); // Attach 25 to the back -> [25]
    cart_prices.push(40); // Attach 40 to the back -> [25, 40]

    let mut scores = vec![80, 90, 95]; // Rust infers `Vec<i32>` automatically!

    // 2. Removing from the end with `.pop()` returns `Option<T>`:
    let last_removed = scores.pop(); // Some(95); if empty, safely returns None!

    // 3. Direct indexing `[i]` vs. Safe `.get(i)`:
    let first: i32 = scores[0];              // Fast, but PANICS if index >= len!
    let safe_tenth: Option<&i32> = scores.get(10); // Returns `None` — NEVER crashes!

    // 4. Immutable loop (borrows read-only `&i32`):
    for score in &scores {
        println!("Score: {score}");
    }

    // 5. Mutable loop (borrows `&mut i32`; `*` dereferences to update the number in place):
    for score in &mut scores {
        *score += 10; // Adds 10 bonus points directly inside each train car!
    }
    println!("Removed: {last_removed:?}, First: {first}, Tenth: {safe_tenth:?}");
}
```

**Line-by-Line Breakdown:**
- **`Vec::new()` vs `vec![...]`**: When a vector starts empty and you haven't pushed yet, write `Vec<i32>` so Rust knows what cargo the train carries. With `vec![80, 90, 95]`, Rust sees integers and infers `Vec<i32>`.
- **`.pop()`**: Because someone might call `.pop()` on an **empty** train, Rust returns `Option<T>` (`Some(value)` or `None`) so an empty list never crashes your app.
- **`scores[0]` vs `scores.get(10)`**: Use `scores[i]` only when you are 100% mathematically sure `i` is in bounds. Whenever an index comes from user input or external data, use `scores.get(i)` and handle `Some` / `None`.
- **`*score += 10`**: Inside `for score in &mut scores`, `score` has type `&mut i32` (a mutable pointer to the slot). The star `*score` ("dereference") follows that pointer to modify the actual number stored inside the vector.

> [!IMPORTANT]
> Never loop with `for item in scores` (without `&`) unless you want to **consume and destroy** the vector! Writing `for item in &scores` borrows each item so `scores` remains usable afterward.

---

### Part B: `String` — Building, Combining & Inspecting UTF-8 Text

```rust
fn demo_strings() {
    // 1. Two identical ways to turn a string literal (`&str`) into an owned `String`:
    let first = String::from("Ada");
    let last = "Lovelace".to_string();

    // 2. Growing a `String` in place:
    let mut banner = String::from("Welcome");
    banner.push_str(", Rustaceans"); // `.push_str(&str)` appends a multi-char slice
    banner.push('!');                // `.push(char)` appends ONE single-quoted character

    // 3. Combining strings cleanly WITHOUT losing ownership using `format!`:
    let full_profile = format!("{first} {last} — {banner}");
    // Both `first` and `last` are STILL valid here because `format!` only borrows them!

    // 4. Searching, replacing, and splitting:
    let has_ada: bool = full_profile.contains("Ada");
    let updated: String = full_profile.replace("Welcome", "Hello");
    let words: Vec<&str> = updated.split_whitespace().collect();

    println!("{updated} | Ada? {has_ada} | Words: {words:?}");
}
```

**Line-by-Line Breakdown:**
- **`String::from("Ada")` & `"Lovelace".to_string()`**: Both allocate heap memory and copy the text into an owned `String`. Neither is faster; pick whichever reads cleaner.
- **`.push_str("...")` vs `.push('!')`**: Double quotes `"..."` are a string slice (`&str`, 0 or more chars). Single quotes `'!'` are a single `char` (any Unicode scalar value, even `'🦀'`).
- **`format!("{first} {last}")`**: Unlike `first + &last` (which **moves** and consumes `first`), `format!` works just like `println!` — it borrows every variable by reference and hands you back a brand-new `String`!
- **`.chars()`, `.bytes()`, `.split_whitespace()`**: Lazy iterators that walk through characters, raw UTF-8 bytes, or space-separated word slices (`&str`) with zero unnecessary copying.

---

### Part C: `HashMap<K, V>` — Instant Lookups & The `.entry()` Superpower

Unlike `Vec` and `String` (which are loaded automatically in every Rust file), `HashMap` is brought into scope with `use std::collections::HashMap;`:

```rust
use std::collections::HashMap;

fn demo_hashmaps() {
    let mut stock: HashMap<String, u32> = HashMap::new();

    // 1. Inserting & Overwriting:
    stock.insert(String::from("Keyboard"), 10);
    stock.insert(String::from("Keyboard"), 25); // Overwrites 10 -> now 25!

    // 2. Looking up with `.get(&str)` -> returns `Option<&u32>`:
    if let Some(qty) = stock.get("Keyboard") {
        println!("Keyboards in stock: {qty}");
    }

    // 3. Removing a key -> returns `Option<u32>` (the removed value):
    stock.remove("DiscontinuedMouse");

    // 4. The `.entry(key).or_insert(default)` pattern (insert ONLY if missing!):
    stock.entry(String::from("Keyboard")).or_insert(999); // Exists -> stays 25!
    stock.entry(String::from("Monitor")).or_insert(12);   // Missing -> inserts 12!

    // 5. Updating an existing value based on its old value (e.g., counting!):
    let count_ref: &mut u32 = stock.entry(String::from("Monitor")).or_insert(0);
    *count_ref += 5; // Monitor goes from 12 -> 17 in a SINGLE lookup!
}
```

**Slow-Motion Walkthrough of `.entry(key).or_insert(0)`:**
1. `stock.entry(key)` checks the cabinet slot for `key` **once** and returns an `Entry` enum (`Occupied` if found, `Vacant` if empty).
2. `.or_insert(0)` says: *"If the slot is empty, put `0` inside it right now. Either way, hand me back a `&mut u32` mutable reference pointing directly at the number inside the cabinet!"*
3. `*count_ref += 5` dereferences that `&mut u32` pointer to add `5` right in place — no double lookup, no clunky `if map.contains_key(...)` boilerplate!

---

## 💥 Common Beginner Mistakes & How the Compiler Helps You

### Mistake 1: Pushing to a `Vec` While Holding a Reference to an Element

```rust
let mut train = vec![10, 20, 30];
let first_car = &train[0]; // 👈 Immutable borrow of `train` starts here
train.push(40);            // ❌ ERROR: cannot borrow `train` as mutable!
println!("First car: {first_car}"); // 👈 Immutable borrow is still used here
```

**Why does Rust block this?** A `Vec` stores all elements side-by-side. When `train` runs out of spare capacity on the Heap, `train.push(40)` must **allocate a brand-new, larger block of RAM**, copy `[10, 20, 30, 40]` to the new address, and **free the old memory**! If `first_car` still pointed at the old memory address, reading it would read freed memory (a catastrophic bug in C++).

```mermaid
flowchart TD
    Old["🏚️ Old Heap Block (Full: 10, 20, 30)"]
    New["🏢 New Larger Heap Block (10, 20, 30, 40)"]
    Ref["⚠️ Dangling Reference (&train[0])"]
    Old -->|"push(40) copies & frees old block"| New
    Ref -.->|"Would point to freed RAM! Rust stops this at compile time"| Old
```

**✅ Fix:** Either copy simple values (`let first_car = train[0];` for `Copy` types like `i32`), or finish using `first_car` **before** calling `train.push(40)`.

> [!WARNING]
> Slicing a string by byte range like `&greeting[0..2]` will **panic at runtime** if byte `2` lands in the middle of a multi-byte character like `'🦀'`! Prefer `.chars().take(n)` when trimming user text by character count.

### Mistake 2: Indexing `text[0]` on a `String`

```rust
let name = String::from("Sofía");
// let first = name[0]; // ❌ ERROR: `String` cannot be indexed by `{integer}`
let first: Option<char> = name.chars().next(); // ✅ Some('S')
```

### Mistake 3: Moving Owned `String` Keys into `HashMap::insert`

```rust
use std::collections::HashMap;

let product = String::from("Laptop");
let mut prices = HashMap::new();
prices.insert(product, 999); // 👈 `product` is MOVED into `prices`!
// println!("{product}");    // ❌ ERROR: borrow of moved value: `product`
```

**✅ Fix:** Pass `product.clone()` if you still need the original `String` variable afterward, or look it up via `prices.get("Laptop")`.

---

## 🧭 Quick Decision Guide: Which Collection Should I Pick?

```mermaid
flowchart TD
    Q1["❓ What kind of dynamic data are you storing?"]
    Q1 -->|"Ordered list of items"| V["🚂 Vec of T (e.g., cart items, scores, logs)"]
    Q1 -->|"Editable / owned text"| S["📓 String (e.g., usernames, bios, messages)"]
    Q1 -->|"Lookup by unique ID or name"| H["🏨 HashMap of K to V (e.g., inventory, caches, counts)"]
```

| Everyday Question | Best Rust Type | Common Methods You Will Use Daily |
| :--- | :--- | :--- |
| *"Keep items in order & loop through them"* | `Vec<T>` | `.push()`, `.pop()`, `.get(i)`, `.len()`, `.iter()` |
| *"Build, edit, or store UTF-8 text"* | `String` (or `&str` view) | `format!()`, `.push_str()`, `.chars()`, `.split_whitespace()` |
| *"Find or update a value instantly by key"* | `HashMap<K, V>` | `.insert()`, `.get()`, `.get_mut()`, `.entry().or_insert()` |

---

## 🛠️ Hands-On Runnable Examples in This Chapter

Run these commands from the workspace root (or omit `-p collections-and-strings` if your terminal is already inside `05-collections-and-strings`):

| Command | File | What You Will See & Learn |
| :--- | :--- | :--- |
| `cargo run -p collections-and-strings` | [`src/main.rs`](./src/main.rs) | Guided tour of `Vec<T>`, enum-wrapped mixed vectors, UTF-8 `String` byte vs. char anatomy, and `HashMap` word-frequency counting |
| `cargo run -p collections-and-strings --example shopping_cart_and_inventory` | [`examples/shopping_cart_and_inventory.rs`](./examples/shopping_cart_and_inventory.rs) | Real-world E-Commerce Warehouse & Cart Manager: stock checks, mutating inventory via `.get_mut()`, promo discounts & itemized receipts |
| `cargo run -p collections-and-strings --example student_gradebook` | [`examples/student_gradebook.rs`](./examples/student_gradebook.rs) | Multilingual Classroom Gradebook (`HashMap<String, Vec<u32>>`): international UTF-8 names (`"Ayşe"`, `"Kenji"`, `"Sofía"`), averages & top student |
| `cargo test -p collections-and-strings` | All targets | Runs every unit test across `main.rs` and both real-world example programs |

---

## 🧩 Practice Exercises

Try solving each challenge yourself before clicking to reveal the full solution!

### Exercise 1: Safe Vector Statistics (`min`, `max`, `average`)
Write a function `summarize(nums: &[i32]) -> Option<(i32, i32, f64)>` that returns `None` if the slice is empty, or `Some((min, max, average))` otherwise.

<details>
<summary>💡 View Solution</summary>

```rust
fn summarize(nums: &[i32]) -> Option<(i32, i32, f64)> {
    let &first = nums.first()?; // Safely returns `None` if `nums` is empty!
    let mut min = first;
    let mut max = first;
    let mut sum: i64 = 0;

    for &n in nums {
        if n < min {
            min = n;
        }
        if n > max {
            max = n;
        }
        sum += i64::from(n);
    }

    let average = sum as f64 / nums.len() as f64;
    Some((min, max, average))
}
```

</details>

### Exercise 2: Safe UTF-8 Username Initials Extractor
Write a function `initials(full_name: &str) -> String` that extracts the uppercase first character of every whitespace-separated word — working accurately on international UTF-8 names like `"ayşe yılmaz"` ➡️ `"AY"` and `"όλγα παππά"` ➡️ `"ΟΠ"`.

<details>
<summary>💡 View Solution</summary>

```rust
fn initials(full_name: &str) -> String {
    let mut result = String::new();
    for word in full_name.split_whitespace() {
        if let Some(first_char) = word.chars().next() {
            for upper_char in first_char.to_uppercase() {
                result.push(upper_char);
            }
        }
    }
    result
}
```

</details>

### Exercise 3: Character Frequency Counter with `.entry().or_insert()`
Write a function `letter_counts(text: &str) -> std::collections::HashMap<char, usize>` that counts how many times each non-whitespace character appears (case-insensitively).

<details>
<summary>💡 View Solution</summary>

```rust
use std::collections::HashMap;

fn letter_counts(text: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for ch in text.chars() {
        if !ch.is_whitespace() {
            for lower in ch.to_lowercase() {
                *counts.entry(lower).or_insert(0) += 1;
            }
        }
    }
    counts
}
```

</details>

---

<div align="center">

[⬅️ Previous: 04 Structs & Enums](../04-structs-and-enums/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 06 Error Handling](../06-error-handling/README.md)

</div>
