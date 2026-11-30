# 🧭 Module 02: Control Flow & Functions

<div align="center">

[⬅️ Previous: 01 Variables & Data Types](../01-variables-and-data-types/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 03 Ownership & Memory](../03-ownership-and-memory/README.md)

![Level: Beginner](https://img.shields.io/badge/Level-Zero%20Experience%20Friendly-2ea043?style=flat-square)
![Edition: 2021](https://img.shields.io/badge/Rust-Edition%202021-f74c00?style=flat-square)
![Runnable: 3 Programs](https://img.shields.io/badge/Runnable-3%20Hands--On%20Programs-0969da?style=flat-square)

</div>

---

In Module 01, our programs ran strictly from top to bottom like a train on a single straight track. Real software needs **reusable building blocks** (functions), **smart decisions** (`if / else`), and **repetition** (loops). This chapter teaches all three from scratch—even if you have never written a single line of code before.

---

## ☕ Zero-Code Everyday Analogy: Kitchen Appliances & Road Intersections

Before looking at Rust syntax, picture three everyday experiences you already understand:

1. **Functions are Kitchen Appliances ☕**: Think of an espresso machine. You feed it **inputs** (coffee beans + water), the machine performs a hidden step-by-step **process** inside, and it hands you back an **output** (a hot cup of espresso). You don't rebuild the espresso machine every morning—you just press a button to reuse it! Some appliances, like a kitchen timer chime, perform an action without handing back an object—in Rust, that "empty handoff" is written `()`.
2. **Decisions (`if / else`) are Road Intersections 🚦**: Imagine driving with GPS. At a fork in the road, GPS checks a live condition: *"Is highway traffic jammed?"* If **true**, take the scenic detour; **otherwise** (`else`), stay on the highway.
3. **Loops (`for`, `while`, `loop`) are Workout Sets 🏋️**:
   - `for` loop → *"Do exactly **10** push-ups (count 1 through 10)."*
   - `while` loop → *"Keep jogging **while** your heart rate is under 150 BPM."*
   - `loop` → *"Jump rope non-stop **until** the coach blows the whistle (`break`!)."*

```mermaid
flowchart LR
    subgraph Appliance["☕ Function (Coffee Machine)"]
        In["Inputs: Beans + Water"] --> Brew["Process: Grind & Brew"] --> Out["Output: Hot Espresso"]
    end
    subgraph Road["🚦 Control Flow (GPS & Workouts)"]
        Fork{"Traffic Jammed?"} -->|Yes| Left["Take Detour (if)"]
        Fork -->|No| Right["Stay on Highway (else)"]
        Right --> Lap["🔁 Repeat Laps (for / while / loop)"]
    end
```

---

## 🔬 Anatomy of a Function (Every Symbol Translated)

Let's build a real tip calculator function and translate **every single symbol** into plain English:

```rust
fn calculate_tip(bill: f64, percent: f64) -> f64 {
    bill * (percent / 100.0)
}
```

| Rust Piece | Plain-English Translation | Why Rust Needs It |
| :--- | :--- | :--- |
| `fn` | *"Define a **f**u**n**ction named..."* | Tells Rust you are building a reusable recipe. |
| `calculate_tip` | The function's name (`snake_case` by convention) | Lowercase words joined by `_` so you can call it later. |
| `( ... )` | The input slot tray (parameter list) | Holds all ingredients required to run the function. |
| `bill: f64` | First input named `bill`, decimal number (`f64`) | Rust *always* asks for parameter types up front—no guessing! |
| `, percent: f64` | Second input named `percent`, also `f64` | Commas separate multiple inputs. |
| `-> f64` | *"Hands back (`->`) a decimal number (`f64`)"* | Promises the exact type the caller will receive back. |
| `{ ... }` | The machine's body (code block) | Everything between curly braces runs top-to-bottom. |
| `bill * (percent / 100.0)` | **Tail expression** (notice: **NO `;`!**) | Without a `;`, the final line automatically becomes the return value! |

### 💡 Crucial Concept: Statements vs. Expressions

Most languages blur the line between "doing an action" and "producing a value." Rust makes a crystal-clear distinction, and once you spot the semicolon rule, Rust feels effortless:

| Category | Ends with `;`? | Produces a Value? | Real Rust Examples |
| :--- | :---: | :---: | :--- |
| **Statement** | ✅ **Yes** | ❌ **No** (performs an action) | `let tax = 4.50;` or `println!("Hi!");` |
| **Expression** | ❌ **No** | ✅ **Yes** (evaluates to a value!) | `10 + 5`, `bill * 0.15`, `if ok { 1 } else { 0 }` |

Even a `{ ... }` curly-brace block is an expression! It runs statements inside and evaluates to its final semicolon-free line:

```rust
let total_bill = {
    let meal = 40.0;
    let tip = calculate_tip(meal, 15.0); // Statement (;): stores 6.0 in `tip`
    meal + tip                           // Expression (NO ;): hands 46.0 out to `total_bill`!
};
```

> [!TIP]
> **Mental Shortcut:** Think of a semicolon `;` as **closing the box and throwing away the output**. Leave `;` off the final line of a function or `{ ... }` block when you want that value handed outward!

### 🚪 Early `return` vs. Tail Expressions, and What `()` Means

- **Normal exit (95% of the time):** Put the result on the very last line **without** `return` and **without** `;`.
- **Early exit (`return` keyword):** Use `return` when you want to **bail out early** before reaching the bottom—like a bouncer checking IDs at the door (called a *guard clause*):

```rust
fn safe_divide(top: f64, bottom: f64) -> f64 {
    if bottom == 0.0 {
        return 0.0; // 🚪 Early exit! Stop right here so we never divide by zero.
    }
    top / bottom    // ✅ Normal exit at the bottom: no `return`, no semicolon!
}
```

- **What is `()` (the Unit Type)?** Pronounced *"unit"*, `()` looks like an empty pair of parentheses because it represents an **empty value** (similar to `void` in C++/Java or `None` in Python). If a function has no `-> ReturnType` written in its header (like `fn main()` or `fn print_banner()`), it secretly returns `()`.

---

## 🌍 Rust vs. Python, JavaScript & C++

Coming from (or curious about) another language? Here are three places where Rust prevents classic bugs by design:

### 1. Readable `if / else` Expressions (No Cryptic `? :` Ternary!)

Because `if` is an **expression** in Rust, you don't need a special ternary operator to pick between two values:

| Language | Picking a Value Conditionally | Notes |
| :--- | :--- | :--- |
| **C++ / JavaScript** | `const fee = isVip ? 0 : 10;` | Compact, but nested `? :` quickly becomes unreadable. |
| **Python** | `fee = 0 if is_vip else 10` | Reads backward (*result first, condition middle*). |
| **Rust 🦀** | `let fee = if is_vip { 0 } else { 10 };` | Uses normal `if / else` syntax! Note the `;` closing `let fee = ...;`. |

### 2. Zero "Truthiness" Traps (Real Booleans Only!)

In JavaScript or Python, non-boolean values silently pretend to be `true` or `false` (`if (0)`, `if ("")`, `if ([])`—where `[]` is falsy in Python yet *truthy* in JavaScript!). Rust **refuses to guess**: conditions after `if` and `while` **must** be an actual `bool` (`true` or `false`).

```rust
let unread_messages = 3;
let username = "Ferris";

// ❌ ERROR in Rust: `if unread_messages` -> expected `bool`, found integer
// ✅ CLEAR in Rust: say what you actually mean!
if unread_messages > 0 && !username.is_empty() {
    println!("{username} has {unread_messages} messages.");
}
```

Combine boolean checks with three everyday logical operators:
- `&&` (**AND**): Both sides must be `true` (`age >= 18 && has_ticket`).
- `||` (**OR**): At least one side must be `true` (`is_weekend || is_holiday`).
- `!` (**NOT**): Flips `true` ↔ `false` (`!is_locked` reads as *"not locked"*).

### 3. Crystal-Clear Ranges vs. C-Style Off-by-One Loops

Compare C++/JavaScript's classic three-part `for` header with Rust's explicit range syntax:

```text
C++ / JS :  for (int i = 0; i < 5; i++)   // Easy to write `<=` by mistake!
Rust 0..5:  for i in 0..5                 // Exclusive end: 0, 1, 2, 3, 4  (stops BEFORE 5)
Rust 1..=5: for i in 1..=5                // Inclusive end: 1, 2, 3, 4, 5  (INCLUDES 5 because of `=`)
```

---

## 🔁 Mastering All 3 Loops (`for`, `while`, `loop`)

Every repetition job in Rust fits cleanly into one of three loops:

```mermaid
flowchart TD
    Start{"How many times will we repeat?"}
    Start -->|"Known count, range, or list"| For["🎯 for item in 1..=5\n(Safest & most common — zero infinite-loop risk)"]
    Start -->|"Depends on a changing condition"| While["⏳ while fuel > 0\n(Checks condition BEFORE every lap)"]
    Start -->|"Run until manual exit or compute a result"| Loop["♾️ loop { ... break answer; }\n(Runs forever until break — can return a value!)"]
```

### 1. `for` — Stepping Through Ranges & Collections (Your #1 Choice)

Use `for` whenever you know the range or array ahead of time. Add `.rev()` to count backward!

```rust
// Counting down with an inclusive range reversed: 3, 2, 1
for second in (1..=3).rev() {
    println!("T-minus {second}...");
}

// Looping directly over items in an array
let temperatures = [21.5, 23.0, 19.8];
for temp in temperatures {
    println!("Recorded: {temp} °C");
}
```

### 2. `while` — Repeating While a Condition Stays `true`

Use `while` when you don't know how many laps it will take—like PIN retries or draining a battery:

```rust
let mut battery = 50;
while battery >= 20 {
    println!("Streaming video... battery at {battery}%");
    battery -= 15; // Always update state so the loop eventually stops!
}
```

### 3. `loop` — Infinite Retries & Returning a Value with `break`

Unlike `while`, `loop` runs unconditionally until it hits `break`. Better yet, `loop` is an **expression**—you can pass a value right after `break` to hand an answer out of the loop!

```rust
let mut n = 1;
let first_power_above_1000 = loop {
    n *= 2;
    if n > 1000 {
        break n; // 🎯 Exits the loop AND assigns `1024` to `first_power_above_1000`!
    }
};
```

### ⏭️ Controlling Laps: `continue`, `break`, and Loop Labels (`'outer:`)

- `continue;` — *"Skip the rest of **this** lap and jump straight to the next lap."*
- `break;` — *"Exit this loop **immediately**."*
- **Loop Labels (`'label:`):** When you put a loop inside another loop (like scanning rows and columns of cinema seats), a plain `break` only exits the **inner** loop. Prefix the outer loop with a single-apostrophe label like `'search:` so you can break out of **both** loops in one clean jump:

```rust
let mut found_seat = (0, 0);

'search: for row in 1..=3 {
    for col in 1..=4 {
        if row == 2 && col == 3 {
            found_seat = (row, col);
            break 'search; // 🚀 Jumps completely out of BOTH `col` and `row` loops!
        }
    }
}
```

> [!NOTE]
> Loop labels start with a single apostrophe (`'search`, `'outer`) so Rust never confuses them with variable or function names.

---

## 💥 Common Beginner Mistakes & Friendly Compiler Help

Rust's compiler (`rustc`) acts like a patient tutor. Here are the top three mistakes everyone hits on Day 2—and how to read the fix:

### Mistake 1: The Accidental Semicolon `;` on a Return Line

```rust
fn square(x: i32) -> i32 {
    x * x; // ❌ Oops! That `;` throws away the number and returns `()` (unit)!
}
```

**What Rust tells you:**
```text
error[E0308]: mismatched types
 --> src/main.rs:1:22
  |
1 | fn square(x: i32) -> i32 {
  |    ------            ^^^ expected `i32`, found `()`
2 |     x * x;
  |          - help: remove this semicolon to return this value
```
**Fix:** Delete `;` so `x * x` stays an expression.

### Mistake 2: Mismatched Types in `if` and `else` Branches

```rust
// ❌ ERROR: `if` gives an integer (`i32`), `else` gives text (`&str`)!
let status = if score >= 50 { 100 } else { "Failed" };
```

Every Rust variable must have **one** concrete type known before the program runs, so both branches of an `if / else` expression must return the **exact same type** (for example, `"100"` and `"Failed"`, or `100` and `0`). Also remember: if you assign `let x = if ...`, you **must** include an `else` branch—otherwise, what would `x` be when the `if` condition is `false`?

### Mistake 3: Writing `1..5` When You Wanted `1..=5`

```rust
for day in 1..5 {
    println!("Day {day}"); // Prints Day 1, 2, 3, 4 — Day 5 is missing!
}
```

> [!WARNING]
> Always ask yourself: *"Do I want the upper number included?"* Use `0..n` when indexing from zero (`n` items total: `0` through `n - 1`), and use `1..=n` when counting human-style from `1` up to and **including** `n`!

---

## 🛠️ Hands-On Examples in This Folder

Run every program below from anywhere in the workspace (or inside `02-control-flow-and-functions`):

| Target | File | What You Will See in Action | Command to Run |
| :--- | :--- | :--- | :--- |
| **Chapter Tour** | [`src/main.rs`](./src/main.rs) | Tip calculator, early `return`, `if/else` expressions, boolean logic, `loop` value return, `'search:` labels, `while`, `for` & tests | `cargo run -p control-flow-and-functions` |
| **ATM Simulator** | [`examples/atm_machine_simulator.rs`](./examples/atm_machine_simulator.rs) | 3-attempt PIN lock (`while`), deposits, overdraft-guarded withdrawals, loyalty tiers, and formatted receipt | `cargo run -p control-flow-and-functions --example atm_machine_simulator` |
| **Grade & BMI Tool** | [`examples/grade_and_bmi_calculator.rs`](./examples/grade_and_bmi_calculator.rs) | Exam scores → letter grades + honors remarks, class average loop, and height/weight → WHO BMI categories | `cargo run -p control-flow-and-functions --example grade_and_bmi_calculator` |
| **Unit Tests** | All files above | Automated checks verifying every helper function's math and edge cases | `cargo test -p control-flow-and-functions --all-targets` |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

Test your new superpowers! Create a scratch function in [`src/main.rs`](./src/main.rs) or predict the code before opening each solution.

### Exercise 1: Calendar Leap Year Checker 📅
Write a function `is_leap_year(year: i32) -> bool` using a single boolean expression (no `if` needed, or clean `if / else`!).
- **Rule:** A year is a leap year if it is divisible by `4` **AND** (`!` divisible by `100` **OR** divisible by `400`).
- Test cases: `2024` → `true`, `1900` → `false`, `2000` → `true`, `2025` → `false`.

<details>
<summary>💡 View Solution</summary>

```rust
fn is_leap_year(year: i32) -> bool {
    // `%` gives the remainder after division (`year % 4 == 0` means evenly divisible by 4).
    // No semicolon at the end -> returns `true` or `false` directly!
    (year % 4 == 0) && (year % 100 != 0 || year % 400 == 0)
}

fn main() {
    for year in [1900, 2000, 2024, 2025] {
        println!("Is {year} a leap year? {}", is_leap_year(year));
    }
}
```

</details>

### Exercise 2: Smart Package Shipping Calculator 📦
Write `shipping_cost(order_total: f64, weight_kg: f64, is_express: bool) -> f64`:
1. If `weight_kg <= 0.0`, bail out immediately with `return 0.0;` (invalid empty package).
2. Base shipping is `0.0` (free!) when `order_total >= 75.0`; otherwise `5.99` for packages up to `2.0` kg, or `12.99` for heavier packages.
3. Add a `9.50` surcharge if `is_express` is `true`, and return the total shipping cost.

<details>
<summary>💡 View Solution</summary>

```rust
fn shipping_cost(order_total: f64, weight_kg: f64, is_express: bool) -> f64 {
    if weight_kg <= 0.0 {
        return 0.0; // Early guard return for invalid weight
    }

    let base_fee = if order_total >= 75.0 {
        0.0
    } else if weight_kg <= 2.0 {
        5.99
    } else {
        12.99
    };

    let express_surcharge = if is_express { 9.50 } else { 0.0 };
    base_fee + express_surcharge // Tail expression returns total!
}

fn main() {
    println!("Small standard ($30, 1.2kg): ${:.2}", shipping_cost(30.0, 1.2, false));
    println!("VIP express ($90, 5.0kg):    ${:.2}", shipping_cost(90.0, 5.0, true));
}
```

</details>

### Exercise 3: Collatz "Hailstone" Step Counter ☄️
Pick any positive whole number `n` (`u64`) and repeat until `n` reaches `1`:
- If `n` is **even**, divide it by `2` (`n / 2`).
- If `n` is **odd**, multiply by `3` and add `1` (`3 * n + 1`).

Write `collatz_steps(start: u64) -> u32` that counts how many steps it takes to reach `1` (return `0` early if `start <= 1`). For `start = 6`, the path is `6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1` (`8` steps!).

<details>
<summary>💡 View Solution</summary>

```rust
#[allow(clippy::manual_is_multiple_of)]
fn collatz_steps(start: u64) -> u32 {
    if start <= 1 {
        return 0; // Guard against 0 or 1 so we never loop forever on 0!
    }

    let mut current = start;
    let mut steps = 0;

    while current > 1 {
        current = if current % 2 == 0 {
            current / 2
        } else {
            3 * current + 1
        };
        steps += 1;
    }

    steps
}

fn main() {
    for n in [1, 6, 27] {
        println!("Start = {n:>2} reaches 1 in {} steps", collatz_steps(n));
    }
}
```

</details>

---

<div align="center">

[⬅️ Previous: 01 Variables & Data Types](../01-variables-and-data-types/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 03 Ownership & Memory](../03-ownership-and-memory/README.md)

</div>
