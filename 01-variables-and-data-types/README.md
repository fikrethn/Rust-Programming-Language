# 📦 Chapter 01: Variables, Mutability & Data Types

<div align="center">

[⬅️ Previous: 00 Getting Started](../00-getting-started/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md)

![Level: Zero Experience Welcome](https://img.shields.io/badge/Level-Zero%20Experience%20Welcome-2ea043?style=flat-square)
![Edition: Rust 2021](https://img.shields.io/badge/Rust-2021%20Edition-f74c00?style=flat-square)
![Hands-On: 3 Runnable Programs](https://img.shields.io/badge/Hands--On-3%20Runnable%20Programs-0969da?style=flat-square)

</div>

---

Welcome to your very first chapter of real Rust programming! 🎉 Even if you have **never written a single line of code before**, this guide walks through every word, symbol, and number step by step in plain English.

---

## ☕ Zero-Code Everyday Analogy: Labeled Storage Boxes

Inside your computer's RAM (short-term memory), data lives in billions of numbered slots with scary addresses like `0x7ffee4b8`. Humans shouldn't have to memorize addresses like that!

A **variable** is simply a **labeled storage box** placed on a shelf in your computer's memory. You write a friendly name on the outside (like `score` or `coffee_price`) and put a value inside.

In Rust, you have **four ways** to label and seal your storage boxes:

1. **🔒 `let` (Sealed Packing Tape — Rust's Default!):** You put `5` inside a box labeled `apples` and tape it shut. Anyone can look inside and read `5`, nobody can secretly swap it for `99`. This is called **immutability** (*unable to mutate/change*).
2. **🔓 `let mut` (Whiteboard Label / Resealable Lid):** Adding `mut` (*mutable*) puts a hinged lid on the box. You can open it later and update the value inside (as long as the new value is the **same kind of thing** — whole numbers stay whole numbers!).
3. **🏛️ `const` (Engraved in Stone):** A permanent rule carved into the wall *before the store even opens* (like `MINUTES_PER_HOUR = 60`). It can never change, always uses `SCREAMING_SNAKE_CASE`, and always states its exact type.
4. **🌗 Shadowing (`let` Again — Brand-New Box, Same Shelf Spot):** What if you receive a messy paper note `"  42  "` and want to turn it into the clean number `42`? Writing `let answer = ...` a second time retires the old box and puts a **brand-new sealed box** (even of a totally different size/type!) under the same great name.

```mermaid
flowchart TD
    subgraph Shelf["📦 Your Computer's Memory Shelf"]
        B1["🔒 let apples = 5 (Sealed Tape: Read Only)"]
        B2["🔓 let mut score = 0 (Resealable Lid: Can Update Value)"]
        B3["🏛️ const MAX_LIVES: u8 = 3 (Carved in Stone at Compile Time)"]
        B4["🌗 let input = '42' ➔ let input = 42 (Shadowing: Fresh Box, New Type!)"]
    end
```

```rust
const MINUTES_PER_HOUR: u32 = 60; // 🏛️ Engraved in stone (type `: u32` required)

fn main() {
    let birth_year = 2001;        // 🔒 Sealed! Cannot be changed later
    let mut score = 0;            // 🔓 Unlocked! Can be updated
    score = 10;                   // ✅ Works because `score` is marked `mut`

    // 🌗 Shadowing: retire the text box and create a brand-new number box!
    let spaces = "   ";           // Box #1 holds text (&str)
    let spaces = spaces.len();    // Box #2 holds a whole number (usize = 3), sealed!
    println!("Year: {birth_year}, Score: {score}, Spaces: {spaces}, Hour: {MINUTES_PER_HOUR}m");
}
```

> [!TIP]
> **Why does Rust seal boxes by default?** Imagine reading a 500-line recipe where every ingredient could secretly change halfway through! When you see `let tax_rate = 0.08;`, Rust guarantees *nothing* 300 lines further down accidentally overwrote `tax_rate`. You only add `mut` where change is truly intended.

---

## 🌍 Rust vs. Python, JavaScript & C++

If you have seen code in other languages — or wondered why companies move mission-critical apps to Rust — look at how four popular languages handle a simple variable:

| Feature | 🐍 Python / 🟨 JavaScript | ⚙️ C++ | 🦀 Rust |
| :--- | :--- | :--- | :--- |
| **Creating a variable** | `x = 5` / `let x = 5;` | `int x = 5;` | `let x = 5;` |
| **Can `x` be overwritten by accident?** | ✅ Yes (mutable by default) | ✅ Yes (mutable unless `const`) | ❌ **No!** Sealed unless `let mut x` |
| **Can `x` suddenly become text `"hello"`?** | ✅ Yes (`x = "hello"` runs!) | ❌ No (statically typed) | ❌ **No!** (Unless explicitly shadowed) |
| **Do you have to type `int` every time?** | ❌ No | ⚠️ Often (`int`, or `auto`) | ❌ **No!** Rust *infers* `i32` automatically |
| **Mixed math (`5 + 2.5`)** | Silently converts behind your back | Silently converts (can lose data!) | 🛡️ **Asks you to convert explicitly (`as`)** |

In Python or JavaScript (**dynamically typed** languages), you can write:

```python
price = 19.99
price = "free"       # Allowed!
total = price * 1.08 # 💥 CRASHES while your customer is clicking "Buy"!
```

In C++, types are checked early, *but* variables are unlocked by default (`int count = 5;`) and mixing numbers like assigning `3.9` into an `int` quietly chops off `.9` without asking!

Rust gives you the **best of both worlds**:
- **Clean to write** like Python (`let price = 19.99;` — Rust's **type inference** figures out `price` is a decimal automatically).
- **Safer than C++** because Rust checks every box **before your program ever runs** (*compile time*), preventing accidental edits and sneaky type mix-ups.

---

## 🔬 Every Data Type Explained Slowly & Clearly

Every value in Rust has a **Data Type** so the computer knows how big a box to build and what math rules apply. They fall into two families: **Scalar Types** (one single value) and **Compound Types** (a group of values).

### 1️⃣ Whole Numbers (Integers) — Bit Sizes Demystified!

Why does Rust call whole numbers `i32` or `u8` instead of just `number`? Let's decode those two parts in 30 seconds:

- **First letter (`i` vs `u`):**
  - **`i` = Signed Integer** (*think "**i**ncludes a minus sign"*): can be negative, zero, or positive (`-42`, `0`, `100`).
  - **`u` = Unsigned Integer** (*no minus sign allowed!*): only `0` and positive numbers (`0`, `15`, `255`). Great for ages, item counts, or array lengths that can never be negative!
- **The number (`8`, `16`, `32`, `64`, `128`):** How many **bits** (tiny `0`/`1` light switches in memory) the box uses!
  - **`u8` (8 switches):** $2^8 = 256$ possible patterns → holds **`0` to `255`**.
  - **`i8` (8 switches, split in half for negatives):** holds **`-128` to `127`**.
  - **`i32` (32 switches — Rust's Default!):** holds roughly **`-2.1 billion` to `+2.1 billion`**. Fast and roomy enough for 95% of everyday whole numbers!

| Bit Size | Signed (`-` and `+`) | Unsigned (`0` and `+` only) | Range You Can Store | Everyday Use Case |
| :--- | :--- | :--- | :--- | :--- |
| **8-bit** | `i8` | `u8` | `-128..=127` / `0..=255` | RGB color channels (`0–255`), RPG health, raw bytes |
| **16-bit** | `i16` | `u16` | `-32,768..=32,767` / `0..=65,535` | Network ports (`8080`), sensor readings |
| **32-bit** | **`i32` *(default)*** | `u32` | `±2.14 billion` / `0..=4.29 billion` | Everyday counters, game scores, loop numbers |
| **64-bit** | `i64` | `u64` | Huge (`±9 quintillion`) | World population (`8_100_000_000`), file sizes, timestamps |
| **128-bit** | `i128` | `u128` | Astronomical | Cryptography, ultra-precise financial ledgers |
| **Pointer** | `isize` | `usize` | Matches CPU (`64-bit` on modern PCs) | **Indexing collections** (`array[0]`) and `.len()` |

**👀 Underscores for Human Eyes:** Reading `1000000000` is painful! Rust lets you write `1_000_000_000` (just like commas in `1,000,000,000`). The compiler ignores `_` completely.

#### 🛡️ Integer Overflow Protection (`saturating_add` & `checked_add`)
What happens if a `u8` box (which only holds `0` to `255`) is at `250` and you add `20`?
In older languages like C, `250 + 20` silently wraps around like a car odometer back to `14`! (In a famous classic video game bug, subtracting from `0` wrapped a peaceful leader's aggression score up to `255`!)

Rust protects you:
- Normal `+` / `-` **stops immediately** in debug mode so bugs never hide.
- **`.saturating_add(20)` / `.saturating_sub(50)`** clamps safely at the ceiling (`255`) or floor (`0`) — perfect for game HP or battery percentages!
- **`.checked_add(20)`** returns a safe package (`Some(result)` or `None` if it overflowed), which you'll master in Chapter 05!

```rust
let hp: u8 = 15;
let safe_hp = hp.saturating_sub(50); // Stops safely at 0 instead of crashing or wrapping!
let boosted_hp = hp.saturating_add(250); // Caps safely at 255 (u8::MAX)!
```

---

### 2️⃣ Decimal Numbers (Floating-Point: `f64` & `f32`) and `as` Casting

Numbers with a decimal point are called **floating-point numbers** (*floats*):
- **`f64` *(Rust's Default)*:** 64 bits of double precision (~15–17 decimal digits). Very accurate and just as fast as `f32` on modern laptops/servers.
- **`f32`:** 32 bits of single precision (~6–7 decimal digits). Popular in 3D graphics, game engines, and AI/ML weights where millions of numbers sit in GPU memory.

#### 🔄 Explicit Type Conversion (`as`) — Why Rust Never Guesses!
Suppose you buy `3` coffees (`i32` whole number) at `\$4.50` each (`f64` decimal). In Rust, `3 * 4.50` will not compile until you explicitly convert `3` into a decimal using **`as f64`**:

```rust
let cups: i32 = 3;
let price_per_cup: f64 = 4.50;

// ❌ let total = cups * price_per_cup;          // Error: can't multiply `i32` by `f64`!
let total: f64 = (cups as f64) * price_per_cup;  // ✅ Explicit, crystal-clear: 13.50!
```

> [!IMPORTANT]
> **Why require `as`?** Converting a decimal to an integer (`3.99 as i32`) permanently chops off `.99` to give `3`! By refusing to convert silently, Rust makes sure you never lose pennies in banking code or precision in engineering math by accident.

---

### 3️⃣ Booleans (`bool`) & Characters (`char`)

- **`bool` (True or False):** Takes only two possible values: `true` or `false` (1 byte). Used to answer yes/no questions like `let is_logged_in: bool = true;`. You can flip it with `!` (`!true` becomes `false`).
- **`char` (A Single Character — Single Quotes `' '`!):** Holds **one** Unicode character (4 bytes), meaning English letters, accents, Chinese/Japanese characters, math symbols, and emojis all work out of the box!

```rust
let grade: char = 'A';       // ✅ Single quotes = one `char`
let mascot: char = '🦀';     // ✅ Emojis are valid single characters in Rust!
let greeting: &str = "🦀";   // 📝 Double quotes = text string (can hold 0, 1, or 1,000 chars)
```

---

### 4️⃣ Compound Types: Tuples vs. Fixed-Size Arrays

Sometimes one value belongs with friends! Rust gives you two built-in ways to bundle values together right out of the box:

| Feature | 🍱 Tuple `(A, B, C)` | 📏 Array `[T; N]` |
| :--- | :--- | :--- |
| **Can items have DIFFERENT types?** | ✅ **Yes!** `("Maya", 34, true)` | ❌ **No!** Every item must match `[i32; 4]` |
| **Can the length grow or shrink?** | ❌ Fixed length | ❌ Fixed length *(for growable lists, you'll meet `Vec` later!)* |
| **How do you read the 1st item?** | Dot + zero: `profile.0` (or unpack!) | Square brackets + zero: `scores[0]` |

#### 🍱 Tuples: Packing Different Types Together
```rust
let player: (&str, u8, f64) = ("Aria", 12, 98.5);

// Way 1: Destructuring (unpacking into named variables — super readable!)
let (name, level, accuracy) = player;

// Way 2: Dot-index access (starts at .0!)
let first_item = player.0; // "Aria"
```

#### 📏 Arrays & Zero-Based Indexing (Counting from `0`!)
An array stores a fixed list of the **exact same type**: `[Type; Count]`. You can also pre-fill repeated values with `[value; count]`, like `let zeros = [0; 5];` which creates `[0, 0, 0, 0, 0]`.

**Why do programmers count `0, 1, 2, 3` instead of `1, 2, 3, 4`?**
Think of the index number as **"how many steps to walk from the front door"**:
- The **1st** slot is right at the front door → **0 steps away** (`days[0]`).
- The **2nd** slot is **1 step away** (`days[1]`).

```mermaid
flowchart LR
    D0["Index 0 (1st item): 'Mon'"] --> D1["Index 1 (2nd item): 'Tue'"]
    D1 --> D2["Index 2 (3rd item): 'Wed'"]
    D2 --> D3["Index 3 (4th item): 'Thu'"]
```

```rust
let weekdays: [&str; 4] = ["Mon", "Tue", "Wed", "Thu"];
println!("1st day: {}, 4th day: {}", weekdays[0], weekdays[3]);
```

> [!WARNING]
> **Out-of-Bounds Memory Safety:** In C or C++, reading `weekdays[99]` quietly reads neighboring secret memory (a huge security hole!). Rust checks array boundaries automatically and stops safely instead of leaking corrupted memory.

---

## 💥 Common Beginner Mistakes & How Rust Helps

Seeing a compiler error in Rust does **not** mean you failed — Rust's compiler is famous for being a friendly tutor that tells you *exactly* how to fix the problem! Here are the 4 mistakes every newcomer hits first:

### Mistake 1: Changing a Sealed Variable (`let` without `mut`)
```rust
// ❌ What you wrote:
let apples = 5;
apples = 6; // Compiler Error: cannot assign twice to immutable variable `apples`

// ✅ Fix Option A (if the same box should change):
let mut apples = 5;
apples = 6;

// ✅ Fix Option B (shadowing into a new sealed box):
let apples = 5;
let apples = apples + 1;
```

### Mistake 2: Mixing `i32` and `f64` Without `as`
```rust
let tax: f64 = 1.50;
let base_price: i32 = 10;

// ❌ let total = base_price + tax;          // Error: cannot add `f64` to `i32`
let total = (base_price as f64) + tax;       // ✅ Convert `10` -> `10.0` explicitly!
```

### Mistake 3: Putting a Decimal Into an Integer Box
```rust
// ❌ let score: i32 = 3.5; // Error: expected `i32`, found floating-point number
let score: f64 = 3.5;       // ✅ Use `f64` when you need decimals!
```

### Mistake 4: Counting Array Positions Starting at `1` Instead of `0`
```rust
let medals = ["Gold", "Silver", "Bronze"]; // Indexes are 0, 1, and 2!

// ❌ medals[1] is actually "Silver", and medals[3] crashes (out of bounds)!
let first_place = medals[0]; // ✅ "Gold"
let third_place = medals[2]; // ✅ "Bronze"
```

---

## 🛠️ Hands-On Examples in This Folder

Every file in this folder is 100% runnable right now! Run these commands from the workspace root (or omit `-p variables-and-data-types` if your terminal is already inside `01-variables-and-data-types/`):

| Program | File | What You Will See | Command to Run |
| :--- | :--- | :--- | :--- |
| **Interactive Chapter Tour** | [`src/main.rs`](./src/main.rs) | Live walkthrough of `let`, `mut`, `const`, shadowing, safe `u8` math, `as` casting, tuples & arrays | `cargo run -p variables-and-data-types` |
| **☕ Café Receipt & Currency** | [`examples/coffee_shop_bill.rs`](./examples/coffee_shop_bill.rs) | Real-world coffee order using `const TAX_RATE`, `let mut subtotal`, `as f64`, and discount shadowing | `cargo run -p variables-and-data-types --example coffee_shop_bill` |
| **🛡️ RPG Hero Stats Sheet** | [`examples/character_stats_sheet.rs`](./examples/character_stats_sheet.rs) | Combat simulator using `u8` HP + `saturating_sub`, `(x, y, z)` tuples, `[&str; 4]` inventory & `char` badges | `cargo run -p variables-and-data-types --example character_stats_sheet` |
| **🧪 Chapter Unit Tests** | [`src/main.rs`](./src/main.rs) | Automated checks verifying temperature math, underflow clamping, and zero-based indexing | `cargo test -p variables-and-data-types` |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

Open [`src/main.rs`](./src/main.rs) or create a scratch test and try solving these three warm-ups yourself before clicking the solution!

### Exercise 1: Weather Station Converter 🌡️
1. Create a constant `FREEZING_POINT_F: f64 = 32.0;`.
2. Create an immutable variable `temp_celsius: f64 = 20.0;`.
3. Calculate `temp_fahrenheit` using the formula `temp_celsius * 1.8 + FREEZING_POINT_F` and print both values to 1 decimal place (`{value:.1}`).

<details>
<summary>💡 View Solution</summary>

```rust
const FREEZING_POINT_F: f64 = 32.0;

fn main() {
    let temp_celsius: f64 = 20.0;
    let temp_fahrenheit: f64 = temp_celsius * 1.8 + FREEZING_POINT_F;

    println!("{temp_celsius:.1}°C equals {temp_fahrenheit:.1}°F");
}
```

**Why this works:** Because `temp_celsius`, `1.8`, and `FREEZING_POINT_F` are all `f64` decimals, Rust lets them multiply and add cleanly with full precision (`20.0°C equals 68.0°F`).

</details>

### Exercise 2: Splitting the Pizza Bill 🍕
1. Store `total_bill: f64 = 47.50` and `friends_count: u32 = 4`.
2. Compute `each_person_pays` in `f64` (remember: `u32` and `f64` can't divide directly without `as f64`!).
3. Print how much each friend owes formatted to 2 decimal places (`{each_person_pays:.2}`).

<details>
<summary>💡 View Solution</summary>

```rust
fn main() {
    let total_bill: f64 = 47.50;
    let friends_count: u32 = 4;

    // Convert the whole number `4` into `4.0` explicitly using `as f64`
    let each_person_pays: f64 = total_bill / (friends_count as f64);

    println!("Splitting ${total_bill:.2} four ways: each friend pays ${each_person_pays:.2}");
}
```

**Why this works:** `friends_count as f64` converts `4` (`u32`) into `4.0` (`f64`), avoiding integer division (which would have chopped `47 / 4` down to `11` instead of `11.88`!).

</details>

### Exercise 3: Smart Thermostat & Shadowing 🏠
1. Start with raw sensor text `let reading = "  72  ";`.
2. **Shadow** `reading` twice: first `.trim()` away the spaces, then `.parse::<i32>().expect("valid int")` to turn it into an `i32` number.
3. Store `[68, reading, 70]` in a 3-element array `[i32; 3]` and print the middle sensor's value using zero-based indexing!

<details>
<summary>💡 View Solution</summary>

```rust
fn main() {
    let reading = "  72  ";
    let reading = reading.trim();
    let reading: i32 = reading.parse().expect("valid int");

    let room_sensors: [i32; 3] = [68, reading, 70];
    // Index 0 is 1st (68), Index 1 is 2nd (72), Index 2 is 3rd (70)
    println!("Middle room temperature: {}°F", room_sensors[1]);
}
```

**Why this works:** Shadowing lets `reading` smoothly evolve from messy text (`&str`) into a sealed integer (`i32`) without inventing throwaway variable names, and `room_sensors[1]` grabs the 2nd slot!

</details>

---

<div align="center">

[⬅️ Previous: 00 Getting Started](../00-getting-started/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md)

</div>
