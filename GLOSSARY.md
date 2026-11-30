# 📖 Plain-English Programming Glossary & Rust Symbol Decoder

<div align="center">

[🏠 Back to Root README](./README.md) • [👋 Start Module 00](./00-getting-started/README.md)

![Beginner Friendly](https://img.shields.io/badge/Made%20For-Zero%20Coding%20Experience-2ea043?style=flat-square)

</div>

---

> [!TIP]
> **Bookmark this page!** Whenever you are reading a lesson or looking at `.rs` code and think *"Wait — what does `::` or `&mut` or `Heap` mean again?"*, jump right here for a plain-English translation.

---

## 🔣 Part 1: The Rust Symbol Decoder ("What Does That Punctuation Mean?")

Programming languages use punctuation marks as shortcuts. Once you know what each symbol stands for in English, code reads like regular sentences!

| Symbol | Example in Rust | Plain-English Translation |
| :---: | :--- | :--- |
| **`//`** | `// Hello note` | **Comment:** A note for humans. The computer ignores everything after `//` on that line. |
| **`;`** | `let x = 5;` | **End of Step (Statement):** Works like a period `.` at the end of a sentence. ("Do this step, then move to the next line.") |
| **`=`** | `let age = 25;` | **Put Inside / Assign:** Puts the value on the right (`25`) into the box on the left (`age`). *(Not a math check!)* |
| **`==`** | `if age == 25` | **Is Equal To?:** Asks a yes/no question: *"Are the left and right sides equal?"* |
| **`!=`** | `if age != 0` | **Is NOT Equal To?:** Asks *"Are these two different?"* |
| **`:`** | `let age: u32 = 25;` | **Has Type:** Reads as *"which is of type..."* (`age`, which is an unsigned 32-bit integer). |
| **`->`** | `fn add(a: i32) -> i32` | **Returns / Gives Back:** Shows what kind of value comes *out* of a function. |
| **`=>`** | `1 => println!("One"),` | **Maps To (in `match`):** Reads as *"When you see the pattern on the left, run the code on the right."* |
| **`::`** | `String::from("Hi")` | **Path Separator (Inside Folder/Type):** Like `/` in file folders (`Folder/File`). Means *"Look inside `String` for `from`."* |
| **`.`** | `name.len()` | **Action on a Value (Method):** Asks a specific variable (`name`) to perform an action (`len()`). |
| **`!`** | `println!("Hi!")` | **Macro Call:** When attached to a name (`println!`, `vec!`, `panic!`), it means *"expand this super-helper at compile time."* When in front of a boolean (`!is_ready`), it means **"NOT"**. |
| **`&`** | `&book` | **Shared Borrow (Read-Only View):** *"Let me look at `book` without taking ownership of it."* |
| **`&mut`** | `&mut account` | **Mutable Borrow (Editable View):** *"Let me temporarily edit `account` exclusively, then hand it back."* |
| **`*`** | `*counter += 1;` | **Dereference (Follow the Arrow):** When you hold a reference (`&mut`), `*` reaches through the pointer to touch the actual value inside. (Between two numbers `3 * 4`, it just means multiply!) |
| **`?`** | `let f = open_file()?;` | **Bubble Up Error:** *"If this succeeded (`Ok`), unwrap the value and keep going; if it failed (`Err`), stop this function immediately and hand the error back to whoever called me."* |
| **`<T>`** | `Vec<i32>`, `Option<T>` | **Generic Type Slot:** Reads as *"of"*. `Vec<i32>` means *"a Vector (list) **of** 32-bit integers."* |
| **`\|x\|`** | `\|x\| x * 2` | **Closure Inputs:** Mini inline function! `\|x\| x * 2` means *"give me `x`, and I'll give you `x * 2`."* |
| **`..` / `..=`** | `1..5` / `1..=5` | **Range:** `1..5` counts `1, 2, 3, 4` (stops before 5). `1..=5` counts `1, 2, 3, 4, 5` (includes 5!). |
| **`{}`** | `println!("Hi {name}")` | **Display Placeholder:** Inserts a human-readable value into printed text. *(Also wraps code blocks `{ ... }`!)* |
| **`{:?}`** | `println!("{list:?}")` | **Debug Placeholder:** Prints developer-friendly structure details (great for lists, structs, and enums!). |
| **`_`** | `_ => println!("Other")` | **Wildcard / Ignore:** Means *"anything else"* in `match`, or *"I intentionally don't use this variable"* (`let _unused = 5;`). Visually inside numbers (`1_000_000`), it acts like a comma for readability! |
| **`#[...]`** | `#[derive(Debug)]` | **Attribute Tag:** A sticky note placed above a struct or function giving instructions to the compiler (e.g., `#[test]` marks a test function). |

---

## 🧠 Part 2: Plain-English Programming Words

Never studied Computer Science? No problem — here are the core ideas in everyday language:

### 🖥️ Source Code, Compiler & Binary
- **Source Code (`.rs` file):** Plain text instructions written by humans.
- **Compiler (`rustc`):** A translator + safety inspector. It reads your `.rs` files, checks for mistakes, and outputs a standalone machine program.
- **Binary / Executable (`.exe` on Windows):** The finished machine-code file your CPU runs directly at maximum speed.
- **Compile Time vs. Runtime:**
  - *Compile time* = While your code is being checked and built on your computer (before users ever touch it).
  - *Runtime* = While the finished program is actively running. *(Catching bugs at compile time is 100x safer than crashing at runtime!)*

### 💾 Memory: RAM, Stack & Heap
- **RAM (Memory):** Your computer's fast workbench where running programs keep temporary numbers and text.
- **The Stack:** Ultra-fast, neatly ordered memory for items whose exact size is known up front (like `i32` numbers or `bool` flags). Works like stacking dinner plates: last plate placed on top is the first one removed.
- **The Heap:** Spacious, flexible warehouse memory for data that can grow, shrink, or change size while the program runs (like user-typed `String` messages or dynamic `Vec` lists).

### 🧱 Data & Structure Terms
- **Variable (`let`):** A named box holding a piece of data.
- **Immutable vs. Mutable:**
  - *Immutable (`let x = 5`)* = Read-only once created (like ink on paper).
  - *Mutable (`let mut x = 5`)* = Editable (like pencil on a whiteboard).
- **Data Type:** Tells the computer what kind of data lives in a box (`i32` = whole number, `f64` = decimal number, `bool` = `true`/`false`, `String` = text).
- **Function (`fn`):** A named mini-machine of reusable steps. Takes inputs (*parameters*), performs steps, and optionally outputs a *return value*.
- **Struct (`struct`):** A custom form/blueprint with named fields (e.g., a `User` has a `name`, `email`, and `age`).
- **Enum (`enum`):** A type representing one choice out of a fixed set of possibilities (e.g., `TrafficLight` is `Red`, `Yellow`, **or** `Green`).
- **Trait (`trait`):** A contract of shared abilities (e.g., anything implementing `Printable` promises it knows how to print itself).
- **Crate:** Rust's word for a library or package (downloaded automatically by `cargo` from [crates.io](https://crates.io)).

---

## 🌍 Quick Comparison: How Rust Looks Next to Python, JS & C++

| Task | 🐍 Python | 🟨 JavaScript | ⚙️ C++ | 🦀 **Rust** |
| :--- | :--- | :--- | :--- | :--- |
| **Read-only variable** | *(No true const)* `x = 5` | `const x = 5;` | `const int x = 5;` | `let x = 5;` |
| **Editable variable** | `x = 5` | `let x = 5;` | `int x = 5;` | `let mut x = 5;` |
| **Print text** | `print(f"Hi {x}")` | ``console.log(`Hi ${x}`)`` | `std::cout << "Hi " << x;` | `println!("Hi {x}");` |
| **Missing value** | `None` *(unchecked)* | `null` / `undefined` | `nullptr` *(can crash!)* | `Option<T>` (`Some` / `None`) |
| **Error handling** | `try / except` | `try / catch` | `try / catch` | `Result<T, E>` + `?` |

---

<div align="center">

[🏠 Back to Root README](./README.md) • [👋 Continue to Module 00: Getting Started](./00-getting-started/README.md)

</div>
