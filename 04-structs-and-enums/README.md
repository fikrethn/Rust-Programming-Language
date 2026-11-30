# 🧩 Module 04: Structs, Enums & Pattern Matching

<div align="center">

[⬅️ Previous: 03 Ownership & Memory](../03-ownership-and-memory/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 05 Collections & Strings](../05-collections-and-strings/README.md)

![Level: Beginner-Friendly](https://img.shields.io/badge/Level-Beginner%20Friendly-4ecdc4?style=flat-square)
![No Null Crashes](https://img.shields.io/badge/Safety-Zero%20Null%20Bugs-ff6b6b?style=flat-square)
![Runnable](https://img.shields.io/badge/Runnable-3%20Programs-f74c00?style=flat-square)

</div>

---

## 🎯 What You Will Master in This Chapter

Up to now, we have worked with individual building blocks like numbers (`i32`, `f64`), booleans (`bool`), and text (`String`). Real-world software, however, models **things** and **states**: a customer profile, an online store order, a smart vending machine, or a network message.

In Rust, you model the entire world using two superpowers:
1. **`struct` (Structures)** — Bundle related pieces of data together (*"A **AND** B **AND** C"*).
2. **`enum` (Enumerations)** — Choose exactly one state from a fixed menu of possibilities (*"Variant A **OR** Variant B **OR** Variant C"*), where each choice can carry its own custom data!

---

## ☕ Zero-Code Everyday Analogy: Passport Forms vs. Traffic Lights with Payloads

Imagine you walk into two places on the same morning: a **Passport Office** and a **Package Delivery Counter**.

### 🛂 1. A `struct` Is Like a Passport Form ("AND" Logic)
Every single passport issued has the **exact same boxes** to fill out: Full Name **AND** Birth Year **AND** Country Code **AND** Is Active? You never get a passport that *only* has a Birth Year and skips the Name — every instance fills in **all** fields together. That is a Rust **`struct`**.

### 📦 2. An `enum` Is Like a Package Delivery Status ("OR" Logic with Payloads!)
Now think about tracking an online parcel. At any single moment, your box is in **one — and only one — status**:
- `Preparing` *(no extra info needed yet)* **OR**
- `InTransit(truck_id)` *(carries the delivery truck number!)* **OR**
- `Delivered { signed_by }` *(carries the name of the person who signed for it!)*

A package can **never** be `Preparing` and `Delivered` at once, and `Preparing` never needs a fake empty `"N/A"` signature!

```mermaid
flowchart LR
    subgraph StructWorld["🛂 struct Passport (AND — All Together)"]
        S1["full_name: String"] --- S2["birth_year: u16"] --- S3["country: String"]
    end
    subgraph EnumWorld["📦 enum ParcelStatus (OR — Pick Exactly One)"]
        E0["Choose 1 Active Variant"] --> E1["Preparing"]
        E0 --> E2["InTransit(truck_id: u32)"]
        E0 --> E3["Delivered { signed_by: String }"]
    end
```

> [!TIP]
> **Golden Rule of Data Modeling in Rust:** Reach for a **`struct`** when a thing needs Field A **AND** Field B together. Reach for an **`enum`** when a thing must be State A **OR** State B, especially when different states hold different data!

---

## 🌍 Rust vs. Python, JavaScript/TypeScript & Java/C++

If you have seen other programming languages, Rust's design feels refreshingly clean once you see how the pieces map:

| Concept | Python / JS / Java / C++ | Rust's Approach | Why Rust Wins for Reliability |
| :--- | :--- | :--- | :--- |
| **Objects vs. Data + Behavior** | `class User` mixes fields, inheritance trees, and methods into one tangled hierarchy. | **`struct`** holds pure data; **`impl`** block attaches methods separately. No class inheritance! | You always see exact memory fields in one place, and you never inherit surprise bugs from a 5-layer parent class. |
| **Enums** | C/Java/Python enums are mostly "named integers" (`RED = 0, GREEN = 1`). | **Algebraic Data Types (ADTs)**: each variant can store numbers, strings, or named fields! | Impossible states become unrepresentable (no `error_code` sitting next to a valid `response_body`). |
| **Missing Values (`null`)** | `null` (Java/JS), `undefined` (JS), `None` (Python) can sneak into *any* variable and crash at runtime! | **Zero `null` in safe Rust!** Missing values must explicitly use **`Option<T>`** (`Some(val)` or `None`). | The compiler refuses to compile if you forget to check whether a value is missing! |

### 🚫 Goodbye "Billion-Dollar Mistake" (`Option<T>`)
In JavaScript (`TypeError: Cannot read properties of undefined`), Python (`AttributeError: 'NoneType'`), or Java (`NullPointerException`), any variable might secretly be empty and blow up in production.

Rust has **no `null` keyword**. Instead, Rust's standard library includes this tiny two-choice `enum` automatically everywhere:

```rust
enum Option<T> {
    Some(T), // ✅ Box contains a real value of type `T`
    None,    // 📭 Box is safely empty — nothing inside!
}
```

Because `Option<f64>` and `f64` are **two completely different types**, Rust will never let you accidentally multiply an `Option<f64>` price before unpacking `Some(price)`!

---

## 🔬 Step-by-Step Line-by-Line Dissection

Let's break down every syntax piece you will see in real Rust code — zero guesswork!

### 1️⃣ Defining Structs, `#[derive(...)]`, Update Syntax & Tuple Structs

```rust
// 1. Attribute macro: asks the compiler to auto-write helpful traits for us!
//    - Debug:     lets us inspect the struct with `{:?}` or `{:#?}`
//    - Clone:     lets us duplicate it explicitly with `.clone()`
//    - PartialEq: lets us compare two accounts with `==` and `!=`
#[derive(Debug, Clone, PartialEq)]
struct UserAccount {
    username: String,
    email: String,
    login_count: u64,
    is_active: bool,
}

// 2. Tuple Struct: a named struct whose fields don't need individual names!
//    Great for distinct wrappers like RGB colors or 3D coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RgbColor(u8, u8, u8);
```

Now look at how we create, update, and reuse structs:

```rust
let base_user = UserAccount {
    username: String::from("ferris"),
    email: String::from("ferris@rust-lang.org"),
    login_count: 1,
    is_active: true,
};

// Struct Update Syntax (`..base_user`):
// Copy remaining fields from `base_user` without retyping them!
// (Using `.clone()` here if we still want `base_user` to keep its String fields)
let backup_user = UserAccount {
    username: String::from("ferris_backup"),
    email: String::from("backup@rust-lang.org"),
    ..base_user
};

// Tuple Struct fields are accessed by dot-index (`.0`, `.1`, `.2`):
let rust_orange = RgbColor(247, 76, 0);
println!("Red channel: {}", rust_orange.0); // Prints 247
```

> [!NOTE]
> **Watch Moved Fields in `..base_user`!** In `backup_user` above, we gave new `String` values for both `username` and `email`, so `..base_user` only copied `login_count` (`u64`) and `is_active` (`bool`), which implement `Copy`. `base_user` remains 100% usable! If `..base_user` had moved a `String` field, `base_user` could no longer use that moved field.

---

### 2️⃣ `impl` Blocks: Constructors (`::`) vs. Methods (`&self`, `&mut self`, `self`)

To give a `struct` (or even an `enum`!) actions, open an **`impl`** (*implementation*) block:

```rust
struct Robot {
    name: String,
    battery: u8,
}

impl Robot {
    // 🔹 1. Associated Function (NO `self`): called on TYPE with `::` -> `Robot::new("Atlas")`
    fn new(name: &str) -> Self {
        Self { name: String::from(name), battery: 100 }
    }

    // 🔹 2. Immutable Method (`&self`): read-only borrow, called with `.` -> `bot.status()`
    fn status(&self) -> String {
        format!("🤖 {} is at {}% battery", self.name, self.battery)
    }

    // 🔹 3. Mutable Method (`&mut self`): edits fields in place (requires `let mut bot`)
    fn work(&mut self, cost: u8) {
        self.battery = self.battery.saturating_sub(cost);
    }

    // 🔹 4. Consuming Method (`self`): takes full ownership; `bot` cannot be used afterward!
    fn recycle(self) -> String {
        format!("♻️ Recycled robot '{}' for spare parts!", self.name)
    }
}
```

| First Parameter | Short For | Ownership Effect | Typical Use Case |
| :--- | :--- | :--- | :--- |
| *(none)* | Associated function | Creates or computes without an instance | Constructors like `Robot::new(...)` (called with `::`) |
| **`&self`** | `self: &Self` | **Read-only borrow** (most common!) | Getters, formatting, calculations (`bot.status()`) |
| **`&mut self`** | `self: &mut Self` | **Mutable borrow** (edits in place) | Updating state, draining battery (`bot.work(10)`) |
| **`self`** | `self: Self` | **Takes ownership** (consumes instance) | Closing a connection, converting into another type (`bot.recycle()`) |

---

### 3️⃣ `enum` Variants: Three Shapes in One Type!

Inside a single `enum`, you can freely mix **unit**, **tuple**, and **struct-like** variants (and even attach `impl` methods to the enum!):

```rust
#[derive(Debug, PartialEq)]
enum PaymentMethod {
    Cash,                                        // 1. Unit variant (no extra data)
    GiftCard(String),                            // 2. Tuple variant (1 unnamed String)
    CreditCard { last4: String, limit: f64 },    // 3. Struct variant (named fields!)
}
```

---

### 4️⃣ Exhaustive `match`, Match Guards, `if let` & `let ... else`

#### 🎯 Full Power: `match` (Returns Values + Match Guards + `_` Catch-All)
In Rust, `match` is an **expression** — that means the entire `match` block evaluates to a value you can store in a variable or return from a function!

```mermaid
flowchart TD
    Input["🎲 Value Enters match"] --> Arm1{"Matches Arm 1 + Guard?"}
    Arm1 -- "Yes" --> Out1["✨ Run Arm 1 & Return Result"]
    Arm1 -- "No" --> Arm2{"Matches Arm 2?"}
    Arm2 -- "Yes" --> Out2["✨ Run Arm 2 & Return Result"]
    Arm2 -- "No" --> Wild["🛡️ Fallback Arm (_) — Compiler Guarantees 100% Coverage!"]
```

```rust
fn describe_temperature(reading: Option<i32>) -> &'static str {
    match reading {
        // Match Guard (`if c > 35`): extra condition checked AFTER pattern matches!
        Some(c) if c > 35 => "🔥 Extreme heat warning!",
        Some(c) if c < 0  => "🧊 Freezing conditions!",
        // Matches any remaining `Some(...)` value
        Some(_)           => "🌤️ Comfortable range.",
        // Matches missing sensor reading
        None              => "📡 Sensor offline (no reading).",
    }
}

// `_` catch-all wildcard when matching numbers or open-ended values:
let dice_roll = 4;
let prize = match dice_roll {
    6 => "🏆 Jackpot!",
    1 => "💀 Try again!",
    _ => "🍬 Small candy", // `_` covers every other number (2, 3, 4, 5, ...)
};
```

#### ⚡ Concise Helpers: `if let` and `let ... else`
Sometimes you only care about **one** variant and want to ignore (or bail out on) the rest without writing a 5-line `match`:

```rust
let coupon: Option<&str> = Some("RUST20");

// 1. `if let`: "If `coupon` matches `Some(code)`, run this block; otherwise skip!"
if let Some(code) = coupon {
    println!("🎉 Applying promo code: {code}");
}

// 2. `let ... else`: "Unpack `Some(code)` into the current scope, OR exit early!"
fn redeem_coupon(input: Option<&str>) -> String {
    let Some(code) = input else {
        return String::from("No coupon provided."); // MUST diverge (`return`, `break`, `continue`, `panic!`)
    };
    // Look! `code` is cleanly unpacked at top-level without extra indentation!
    format!("Redeemed {code}!")
}
```

> [!IMPORTANT]
> **The `let ... else` Rule:** The `else { ... }` block in `let Some(x) = ... else { ... }` **must** leave the current flow using `return`, `break`, `continue`, or `panic!`. That is how Rust proves `x` is guaranteed to exist on the very next line!

---

## 💥 Common Beginner Mistakes & How the Compiler Helps You

Rust's compiler errors are famous for acting like a friendly tutor. Here are the **top 3 mistakes** everyone hits in Module 04 — and the exact fixes!

### ❌ Mistake 1: Mutating One Struct Field Without `mut` on the Whole Instance
Unlike JavaScript (`const user = ...; user.age = 30;`), Rust does **not** allow per-field mutability. Either the entire variable binding is `mut`, or every field inside it is locked!

```rust
let bot = Robot::new("Spot");
bot.battery = 80; // ❌ ERROR!
```

**What `rustc` tells you:**
```text
error[E0594]: cannot assign to `bot.battery`, as `bot` is not declared as mutable
 --> src/main.rs:4:5
  |
4 |     bot.battery = 80;
  |     ^^^^^^^^^^^^^^^^ cannot assign
  |
help: consider changing this to be mutable
  |
3 |     let mut bot = Robot::new("Spot");
  |         +++
```
✅ **Fix:** Declare `let mut bot = Robot::new("Spot");`.

---

### ❌ Mistake 2: Non-Exhaustive `match` (`error[E0004]`)
Forgetting to handle `None` (or a newly added enum variant) won't sneak into production — `rustc` stops immediately:

```rust
let score: Option<u32> = Some(95);
match score {
    Some(s) => println!("Score: {s}"),
    // ❌ Forgot `None`!
}
```

**What `rustc` tells you:**
```text
error[E0004]: non-exhaustive patterns: `None` not covered
 --> src/main.rs:3:7
  |
3 | match score {
  |       ^^^^^ pattern `None` not covered
  |
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
4 ~     Some(s) => println!("Score: {s}"),
5 +     None => todo!(),
```
✅ **Fix:** Add the `None => ...` arm (or use `if let Some(s) = score` when you intentionally want to skip `None`).

---

### ❌ Mistake 3: Confusing `::` (Blueprint Namespace) with `.` (Instance Action)
Beginners often mix up `Robot::new(...)` and `bot.status()`:
- **`::` (Double Colon)** looks inside a **Type or Enum Blueprint** before you have an instance: `Robot::new("R2")`, `OrderState::Draft`, `Option::None`.
- **`.` (Dot)** acts on a **Living Value** you already created: `bot.status()`, `order.pay(...)`, `nick.unwrap_or("guest")`.

> [!WARNING]
> Writing `Robot.new("R2")` gives `error[E0423]: expected value, found struct Robot`. Whenever you are calling a constructor or naming an enum variant, reach for **`::`**!

---

## 🛠️ Hands-On Runnable Examples in This Folder

We built **three complete, runnable programs** inside `04-structs-and-enums` so you can see structs, enums, and `Option<T>` solving real problems:

| File | Real-World Scenario | Command to Run | Test Command |
| :--- | :--- | :--- | :--- |
| [`src/main.rs`](./src/main.rs) | **Interactive Chapter Tour**: Classic structs, tuple structs (`RgbColor`), `..update` syntax, `impl` methods, telemetry enums, `Option<T>`, `if let`, `let ... else`, and match guards. | `cargo run -p structs-and-enums` | `cargo test -p structs-and-enums --bin structs-and-enums` |
| [`examples/ecommerce_order_lifecycle.rs`](./examples/ecommerce_order_lifecycle.rs) | **Online Store Order Tracker**: Models `Order` & `OrderState` (`Draft` → `Paid` → `Shipped` → `Delivered` / `Cancelled`), `Option<f64>` coupons, guarded state transitions, and receipts. | `cargo run -p structs-and-enums --example ecommerce_order_lifecycle` | `cargo test -p structs-and-enums --example ecommerce_order_lifecycle` |
| [`examples/vending_machine.rs`](./examples/vending_machine.rs) | **Smart Vending Machine**: Models snack slots (`Option<Snack>`), coin insertion, `VendOutcome` (`Dispensed`, `OutOfStock`, `NeedMoreMoney`, `InvalidSlot`), and exact change calculation. | `cargo run -p structs-and-enums --example vending_machine` | `cargo test -p structs-and-enums --example vending_machine` |

Run every test across the entire module at once with:

```bash
cargo test -p structs-and-enums --all-targets
```

---

## 🧩 Practice Exercises (Try Yourself First!)

Test your new mental model before peeking at the solutions!

### Exercise 1: Build a `Book` Struct with Reading Progress
Create a `struct Book` with `title: String`, `pages: u32`, and `current_page: u32`. Add an `impl Book` block with:
1. `Book::new(title: &str, pages: u32) -> Self` starting at page `0`.
2. `read_pages(&mut self, count: u32)` that advances `current_page` without ever exceeding `pages`.
3. `is_finished(&self) -> bool` returning `true` when `current_page == pages`.

<details>
<summary>💡 View Solution</summary>

```rust
#[derive(Debug, Clone, PartialEq)]
struct Book { title: String, pages: u32, current_page: u32 }

impl Book {
    fn new(title: &str, pages: u32) -> Self {
        Self { title: String::from(title), pages, current_page: 0 }
    }
    fn read_pages(&mut self, count: u32) {
        self.current_page = (self.current_page + count).min(self.pages);
    }
    fn is_finished(&self) -> bool {
        self.current_page >= self.pages
    }
}
```
</details>

---

### Exercise 2: Smart Home `LightState` Enum
Define an `enum LightState` with three variants:
- `Off` (unit variant), `Dimmed(u8)` (brightness `1..=99`), and `Color { r: u8, g: u8, b: u8 }` (RGB mood lighting).

Write `power_watts(state: &LightState) -> f64` using `match` (with a match guard!) returning `0.0` when `Off` or `Dimmed(0)`, `4.5` when `Dimmed(pct)` and `pct <= 50`, `9.0` when `Dimmed(_)` above 50%, and `11.5` when `Color { .. }` (unless all RGB channels are `0`).

<details>
<summary>💡 View Solution</summary>

```rust
#[derive(Debug, PartialEq)]
enum LightState { Off, Dimmed(u8), Color { r: u8, g: u8, b: u8 } }

fn power_watts(state: &LightState) -> f64 {
    match state {
        LightState::Off | LightState::Dimmed(0) => 0.0,
        LightState::Dimmed(pct) if *pct <= 50 => 4.5,
        LightState::Dimmed(_) => 9.0,
        LightState::Color { r, g, b } => if *r == 0 && *g == 0 && *b == 0 { 0.0 } else { 11.5 },
    }
}
```
</details>

---

### Exercise 3: Safe Discount Calculator with `Option<u8>` & `let ... else`
Write `final_ticket_price(base_cents: u32, promo_pct: Option<u8>) -> u32`:
- Use `let Some(pct) = promo_pct else { return base_cents; };` to return the full price immediately if there is no promo code.
- Cap `pct` at `100` so a wild coupon never underflows below zero!

<details>
<summary>💡 View Solution</summary>

```rust
fn final_ticket_price(base_cents: u32, promo_pct: Option<u8>) -> u32 {
    let Some(pct) = promo_pct else {
        return base_cents;
    };

    let clamped_pct = u32::from(pct.min(100));
    let discount = (base_cents * clamped_pct) / 100;
    base_cents - discount
}
```
</details>

---

<div align="center">

[⬅️ Previous: 03 Ownership & Memory](../03-ownership-and-memory/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 05 Collections & Strings](../05-collections-and-strings/README.md)

</div>
