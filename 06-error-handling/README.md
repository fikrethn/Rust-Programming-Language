# 🛡️ Module 06: Bulletproof Error Handling (`Result`, `?` & `panic!`)

<div align="center">

[⬅️ Previous: 05 Collections & Strings](../05-collections-and-strings/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 07 Generics & Traits](../07-generics-and-traits/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-3%20Programs-f74c00?style=flat-square)

</div>

---

## ☕ Zero-Code Everyday Analogy: Fire Alarms vs. Signed Delivery Slips

Imagine managing a busy parcel post office. Two very different kinds of problems can happen during the day:

1. 🚨 **The Building Catches Fire (`panic!`)**  
   Something impossible and unrecoverable happened (a bridge collapsed, internal memory invariant broke). You don't keep stamping envelopes — you pull the **fire alarm**, safely evacuate everyone in order, and shut the building down immediately so nothing worse happens.
2. 📋 **A Customer Wrote an Invalid Zip Code (`Result<T, E>`)**  
   Does the post office burn down when someone writes `"ABCDE"` instead of `"10001"`? **Of course not!** That is an *expected, everyday problem*. The clerk simply hands back a **Delivery Slip** marked either:
   - ✅ **`Ok(StampedParcel)`** — *"Everything checked out! Here is your ready parcel."*
   - ❌ **`Err(InvalidZipCode)`** — *"Sorry, we couldn't ship this — here is the exact reason so you can fix it."*

```mermaid
flowchart TD
    Problem["⚠️ Something Went Wrong!"]
    Problem -->|"Bug in logic / Impossible state\n(e.g. array index 999)"| Panic["🚨 panic!(...)\nSafely stops program immediately"]
    Problem -->|"Expected real-world failure\n(bad input, missing file, no Wi-Fi)"| Res["📋 Result&lt;T, E&gt;\nReturns Ok(value) or Err(reason)"]
    Res --> Caller["👩‍💻 Caller Must Inspect It!\n(match / unwrap_or / ? operator)"]
```

> [!TIP]
> **Why beginners love this once it clicks:** In Rust, functions never secretly explode behind your back. Just by looking at a function's first line (`-> Result<Receipt, BankError>`), you immediately know *whether* it can fail and *every exact reason* why!

---

## 🌍 How Rust Compares to Python, JavaScript & Go

In Python, JavaScript, Java, or C++, almost any function can throw an invisible **Exception**:

```python
# 🐍 Python: Looks completely innocent... until user types "twenty"!
age = int(user_input)  # 💥 Raises ValueError and crashes if you forgot try/except!
```

```javascript
// 🟨 JavaScript: Worse — it doesn't even complain, it silently poisons your math!
const age = parseInt("twenty"); // Returns `NaN` (Not-a-Number) -> ₹NaN on checkout!
```

```rust
// 🦀 Rust: Honest right on the front door!
let age_result: Result<u32, _> = "twenty".parse();
// You CANNOT accidentally do math on `age_result` until you handle `Ok` vs `Err`!
```

| Language | Error Mechanism | Can You Accidentally Ignore an Error? | Runtime Cost |
| :--- | :--- | :---: | :---: |
| **Python / JS / Java** | `try / catch` Exceptions | ❌ Yes (unhandled crash at 3 AM!) | Heavy stack-unwinding tables |
| **Go / C** | Return `(val, err)` or `-1` | ❌ Yes (easy to ignore `err` and read `val`!) | Zero, but verbose `if err != nil` |
| **🦀 Rust** | **`Result<T, E>` + `?`** | ✅ **No! Compiler forces you to handle it** | **Zero (plain enum value!)** |

---

## 🔬 Concept-by-Concept & Line-by-Line Dissection

### 1️⃣ Unrecoverable Bugs: `panic!`, `.unwrap()`, and `.expect()`

```rust
// Immediately stops the program with a clear message and line number:
// panic!("Database connection pool corrupted!");

let good: Result<i32, _> = "42".parse();
let num = good.expect("Hardcoded string '42' is always a valid integer");
```

| Helper | Plain-English Translation | When Should You Use It? |
| :--- | :--- | :--- |
| **`panic!("msg")`** | *"Pull the emergency brake right now!"* | Impossible internal bug / corrupted state |
| **`.unwrap()`** | *"Give me the `Ok` value, or `panic!` with a generic message if `Err`."* | Quick 5-line experiments & `#[test]` functions |
| **`.expect("why")`** | *"Give me the `Ok` value, or `panic!` printing my helpful explanation."* | Startup invariants (e.g., hardcoded regex/constants) |

> [!WARNING]
> **Golden Rule for Production Code:** Never call `.unwrap()` on anything typed by a human, read from a file, or fetched over the internet! Use `match`, `.unwrap_or(...)`, or `?` instead.

---

### 2️⃣ Recoverable Errors: `Result<T, E>` Dissected

`Result` is not compiler magic — it is a regular 2-variant `enum` built into Rust's standard library:

```rust
enum Result<T, E> {
    Ok(T),  // `T` = Type of the success value (e.g., `f64` answer)
    Err(E), // `E` = Type of the error explanation (e.g., `String` or custom enum)
}
```

Let's read a safe division function **symbol by symbol**:

```rust
fn safe_divide(top: f64, bottom: f64) -> Result<f64, String> {
    if bottom == 0.0 {
        return Err(String::from("Cannot divide by zero!"));
    }
    Ok(top / bottom)
}
```

| Piece of Code | Plain-English Meaning |
| :--- | :--- |
| `-> Result<f64, String>` | *"This function returns **either** an `Ok` holding an `f64` decimal, **or** an `Err` holding a `String` message."* |
| `return Err(...)` | *"Stop early and hand back a red failure slip explaining what went wrong."* |
| `Ok(top / bottom)` | *"No semicolon! Wrap the valid math answer inside a green `Ok` envelope and return it."* |

#### Three Clean Ways to Open a `Result`

```rust
// Way A: Full control with `match`
match safe_divide(10.0, 2.0) {
    Ok(answer) => println!("Answer = {answer}"),
    Err(problem) => println!("Oops: {problem}"),
}

// Way B: Safe default value if it fails (`.unwrap_or`)
let port: u16 = "bad_input".parse().unwrap_or(8080); // Safely gives `8080`!

// Way C: Transform the error message with `.map_err`
let parsed = "abc".parse::<i32>().map_err(|_| "Please type digits only!");
```

---

### 3️⃣ The `?` Operator: Rust's Most Loved Shortcut!

Suppose registering an order requires **3 steps that can each fail**:
1. Parse quantity text → might fail!
2. Look up item price → might fail!
3. Charge credit card → might fail!

Writing 3 nested `match` blocks inside each other would look like a giant sideways pyramid. Instead, Rust gives you the single character **`?`**:

```rust
fn calculate_order_total(qty_text: &str, unit_price: f64) -> Result<f64, String> {
    let qty: u32 = qty_text
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("'{qty_text}' is not a positive whole number"))?; // 👈 Look at `?`!

    if qty == 0 {
        return Err(String::from("Quantity must be at least 1"));
    }

    Ok(qty as f64 * unit_price)
}
```

**What does `expression?` literally expand into behind the scenes?**

```rust
// Writing `let qty = parse_qty(raw)?;` is 100% identical to writing:
let qty = match parse_qty(raw) {
    Ok(valid_number) => valid_number, // ✅ Unwrap and store in `qty`!
    Err(err) => return Err(err.into()), // ❌ Exit current function immediately with `Err`!
};
```

```mermaid
flowchart LR
    S1["Step 1: parse_port(raw)?"]
    S1 -- "Ok(8080)" --> S2["Step 2: check_not_reserved(8080)?"]
    S1 -- "Err(InvalidNumber)" --> Bail["↩️ Immediately return Err to caller!"]
    S2 -- "Ok(8080)" --> Done["✅ Return Ok(8080)"]
    S2 -- "Err(PortReserved)" --> Bail
```

---

### 4️⃣ Custom Error Enums + Automatic `From` Conversion

In real projects, returning `String` errors makes it hard for callers to react differently to *"Wrong Password"* vs. *"Account Locked"*. Defining your own **`enum`** gives callers crisp, structured variants, and implementing `From` lets `?` convert standard library errors into your enum automatically!

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum AgeError {
    NotANumber(ParseIntError),
    UnrealisticAge(u8),
}

// 1. Human-readable error message (`{err}`)
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::NotANumber(_) => write!(f, "Age must be written using digits (e.g. 25)"),
            AgeError::UnrealisticAge(a) => write!(f, "Age {a} must be between 13 and 120"),
        }
    }
}

// 2. Teach `?` how to convert `ParseIntError` -> `AgeError` automatically!
impl From<ParseIntError> for AgeError {
    fn from(err: ParseIntError) -> Self {
        AgeError::NotANumber(err)
    }
}
```

---

## 💥 Common Beginner Mistakes & Friendly Compiler Fixes

### Mistake 1: Using `?` inside `fn main()` (which returns `()`)
```rust
fn main() {
    let n: i32 = "42".parse()?; // ❌ Compiler Error E0277!
}
```
**What Rust says:**  
`cannot use the '?' operator in a function that returns '()'`  
**Plain-English Fix:** Remember that `?` tries to `return Err(...)` early! Either handle the `Result` with `match`, **or** change `main`'s signature so `main` itself can return a `Result`:
```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?; // ✅ Works!
    println!("Parsed: {n}");
    Ok(())
}
```

### Mistake 2: Ignoring a `Result` Without Checking It
```rust
safe_divide(10.0, 0.0); // ⚠️ Compiler Warning: unused `Result` that must be used!
```
**Why Rust warns you:** Rust tags `Result` with `#[must_use]`, so you can never accidentally forget to check whether saving a file or charging a payment succeeded!

---

## 🛠️ Hands-On Real-World Examples in This Folder

Run all 3 programs from anywhere in the workspace:

| Program | Command | What It Demonstrates |
| :--- | :--- | :--- |
| **Core Tour** | `cargo run -p error-handling` | `Result`, `match`, `.unwrap_or`, `?` chaining & `From` error conversion |
| **🏦 Bank Transfer Engine** | `cargo run -p error-handling --example bank_transfer_validator` | Atomic transfers guarding frozen accounts, daily limits & overdrafts |
| **📝 Signup Form Parser** | `cargo run -p error-handling --example user_registration_parser` | Multi-field validation (`username`, `email`, `age`, `password`) with `?` |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

### Exercise 1: Safe Square Root
Write `fn safe_sqrt(x: f64) -> Result<f64, &'static str>` that returns `Err("Cannot take square root of a negative number")` if `x < 0.0`, and `Ok(x.sqrt())` otherwise.

<details>
<summary>💡 View Solution</summary>

```rust
fn safe_sqrt(x: f64) -> Result<f64, &'static str> {
    if x < 0.0 {
        Err("Cannot take square root of a negative number")
    } else {
        Ok(x.sqrt())
    }
}

fn main() {
    assert_eq!(safe_sqrt(16.0), Ok(4.0));
    assert!(safe_sqrt(-9.0).is_err());
}
```
</details>

### Exercise 2: Parse `"key=value"` Config Lines with `?`
Write `fn parse_timeout_ms(line: &str) -> Result<u64, String>` that expects `"timeout=1500"`. Split on `'='` using `.split_once('=')` (hint: `.ok_or("Missing '='")?` turns an `Option` into a `Result`!), check that the key is `"timeout"`, and parse the right side into a `u64`.

<details>
<summary>💡 View Solution</summary>

```rust
fn parse_timeout_ms(line: &str) -> Result<u64, String> {
    let (key, raw_val) = line
        .split_once('=')
        .ok_or_else(|| String::from("Missing '=' separator"))?;

    if key.trim() != "timeout" {
        return Err(format!("Expected key 'timeout', found '{}'", key.trim()));
    }

    let ms = raw_val
        .trim()
        .parse::<u64>()
        .map_err(|_| format!("Invalid milliseconds: '{}'", raw_val.trim()))?;

    Ok(ms)
}
```
</details>

### Exercise 3: Temperature Sensor Bounds Error Enum
Create an `enum SensorError { Offline, OutOfRange(f64) }` and write `fn read_safe_celsius(online: bool, temp: f64) -> Result<f64, SensorError>` that rejects offline sensors and temperatures outside `-50.0..=150.0`.

<details>
<summary>💡 View Solution</summary>

```rust
#[derive(Debug, PartialEq)]
enum SensorError {
    Offline,
    OutOfRange(f64),
}

fn read_safe_celsius(online: bool, temp: f64) -> Result<f64, SensorError> {
    if !online {
        return Err(SensorError::Offline);
    }
    if !(-50.0..=150.0).contains(&temp) {
        return Err(SensorError::OutOfRange(temp));
    }
    Ok(temp)
}
```
</details>

---

<div align="center">

[⬅️ Previous: 05 Collections & Strings](../05-collections-and-strings/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 07 Generics & Traits](../07-generics-and-traits/README.md)

</div>
