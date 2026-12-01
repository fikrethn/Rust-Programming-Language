# 🧬 Module 07: Generics, Traits & Lifetimes

<div align="center">

[⬅️ Previous: 06 Error Handling](../06-error-handling/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 08 Iterators & Closures](../08-iterators-and-closures/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-3%20Programs-f74c00?style=flat-square)

</div>

---

## ☕ Zero-Code Everyday Analogy: Shipping Boxes, Driver's Licenses & Library Slips

Three words in Rust often sound academic at first — **Generics**, **Traits**, and **Lifetimes** — yet you already use all three every single day in real life:

1. 📦 **Generics (`<T>`) = A Universal Shipping Box**  
   A cardboard box company doesn't design one factory for *"Boxes that only hold Books"* and a separate factory for *"Boxes that only hold Shoes"*. They design **one** `Box<Item>` blueprint! Whatever `Item` you put inside (`i32`, `f64`, `String`), the box holds it snugly.
2. 🪪 **Traits (`trait`) = An Official Certification / License**  
   An electric scooter, a family sedan, and an 18-wheel truck are built completely differently under the hood. Yet if all three pass the **`RoadLegal` certification** (*implement the `RoadLegal` trait*), you are 100% guaranteed every single one has `.brake()`, `.turn_signal()`, and `.headlights()`!
3. ⏳ **Lifetimes (`'a`) = A Library Return-Date Stamp**  
   If you clip a sticky note pointing to Page 42 of a borrowed library book, your sticky note is only valid **while you still have the book**. Lifetimes (`'a`) are simply tiny date stamps proving to the compiler that **no reference ever outlives the data it points to!**

```mermaid
flowchart TB
    subgraph Polymorphism["🪪 Shared Trait Contract: trait PaymentGateway"]
        Card["💳 struct CreditCard"]
        Wallet["📱 struct ApplePayWallet"]
        Wire["🏦 struct BankTransfer"]
    end
    Card -->|"impl PaymentGateway"| Checkout["🛒 fn checkout(pay: &impl PaymentGateway)"]
    Wallet -->|"impl PaymentGateway"| Checkout
    Wire -->|"impl PaymentGateway"| Checkout
```

---

## 🌍 How Rust Compares to Python, Java/C# & C++

| Feature | 🐍 Python | ☕ Java / C# | ⚙️ C++ | 🦀 **Rust** |
| :--- | :--- | :--- | :--- | :--- |
| **Code Reuse Style** | *Duck Typing* (hope `.pay()` exists at runtime!) | Class Inheritance (`extends`) + Interfaces | Templates (cryptic 80-line errors!) | **Traits + Checked Generics** |
| **Class Inheritance?** | Yes | Yes (deep fragile trees) | Yes (diamond problem!) | **No `extends`!** Uses clean Traits + Composition |
| **Speed of Generics** | Slow (dynamic lookup) | Boxed / Virtual calls | ⚡ Fast (compile-time) | ⚡ **Fast (Monomorphized — zero runtime cost!)** |

> [!TIP]
> **What does *Monomorphization* mean in plain English?**  
> When you write `fn swap<T>(a: T, b: T)` and call it with `i32` and `f64`, the Rust compiler quietly generates `swap_i32` and `swap_f64` behind the scenes at compile time! You write the code **once**, and your CPU runs specialized native code at **100% hardware speed**.

---

## 🔬 Concept-by-Concept & Line-by-Line Dissection

### 1️⃣ Generics (`<T>`): Avoiding Copy-Paste Code

Without generics, finding the first item of a slice would require writing `first_int`, `first_float`, `first_name`... With `<T>`, you write it **once**:

```rust
//        👇 Declare placeholder type `T` inside `<...>` first!
fn first_element<T>(list: &[T]) -> Option<&T> {
    list.first()
}
```

#### Generic Structs & `impl<T>` Blocks
```rust
struct KeyValue<K, V> {
    key: K,
    value: V,
}

// Notice `<K, V>` right after `impl` — it tells Rust K and V are generic slots, not real struct names!
impl<K, V> KeyValue<K, V> {
    fn key(&self) -> &K {
        &self.key
    }
}
```

---

### 2️⃣ Traits (`trait`): Teaching Custom Types Shared Abilities

Let's read a `trait` definition and implementation line by line:

```rust
trait Summarizable {
    // 1. Required method (ends with `;` — every type MUST write its own version!)
    fn headline(&self) -> String;

    // 2. Default method (has `{ ... }` — types get this automatically for free!)
    fn notify_banner(&self) -> String {
        format!("🔔 BREAKING: {}", self.headline())
    }
}

struct WeatherAlert {
    city: String,
    wind_kmh: u32,
}

// Connect the trait to our struct using `impl TraitName for StructName`:
impl Summarizable for WeatherAlert {
    fn headline(&self) -> String {
        format!("High winds ({} km/h) in {}", self.wind_kmh, self.city)
    }
}
```

#### Trait Bounds: Requiring Specific Superpowers on `<T>`

If you write `fn biggest<T>(a: T, b: T) -> T { if a > b { a } else { b } }`, Rust pauses and asks: *"Wait — what if someone passes two `User` structs that don't support `>`?"*  
You add a **Trait Bound** (`T: PartialOrd`) meaning *"any type `T`, as long as `T` knows how to compare with `>` and `<`"*:

```rust
// Syntax 1: Short & friendly (`impl Trait`)
fn print_alert(item: &impl Summarizable) {
    println!("{}", item.notify_banner());
}

// Syntax 2: Generic Trait Bound (great when two parameters must be the EXACT SAME type `T`)
fn pick_greater<T: PartialOrd>(left: T, right: T) -> T {
    if left >= right { left } else { right }
}
```

> [!NOTE]
> **What if I want ONE `Vec` holding *different* structs that share a trait?**  
> Use **`Box<dyn Summarizable>`** (*dynamic dispatch*): `Vec<Box<dyn Summarizable>>` can hold a `WeatherAlert`, a `NewsArticle`, and an `AiModelCard` side-by-side in the same list! (See [`src/main.rs`](./src/main.rs) and [`examples/payment_gateway_plugins.rs`](./examples/payment_gateway_plugins.rs)!)

---

### 3️⃣ Lifetimes (`'a`) Demystified — Zero Fear!

90% of the time, Rust figures out reference lifetimes invisibly (*Lifetime Elision*). There is **only ONE everyday situation** where Rust asks for your help: when a function takes **2+ references in** and returns **1 reference out**:

```rust
// ❌ Without `'a`, Rust wonders: "Does the returned `&str` point into `left` or `right`?"
// ✅ With `'a`, we say: "As long as BOTH `left` and `right` are still alive, the output is alive!"
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
```

| Symbol | Plain-English Meaning |
| :--- | :--- |
| **`'a`** | Pronounced *"tick-A"*. Just a name for a span of time while variables stay alive in scope. |
| **`x: &'a str`** | *"Input `x` is borrowed and stays valid during span `'a`."* |
| **`-> &'a str`** | *"The returned slice is guaranteed valid for that same span `'a` — never dangling!"* |
| **`'static`** | Special lifetime meaning *"lives for the entire program"* (all string literals `"hello"` are `&'static str`!). |

---

## 💥 Common Beginner Mistakes & Friendly Compiler Fixes

### Mistake 1: Doing Math or `>` on an Unconstrained `<T>`
```rust
fn is_bigger<T>(a: T, b: T) -> bool {
    a > b // ❌ error[E0369]: binary operation `>` cannot be applied to type `T`
}
```
**Compiler's exact hint:** `help: consider restricting type parameter 'T': <T: std::cmp::PartialOrd>`  
**Fix:** Write `fn is_bigger<T: PartialOrd>(a: T, b: T) -> bool`.

### Mistake 2: Holding a Reference Inside a Struct Without `<'a>`
```rust
struct Excerpt<'a> {
    quote: &'a str, // ✅ Tells Rust: an `Excerpt` cannot outlive the String `quote` came from!
}
```

---

## 🛠️ Hands-On Real-World Examples in This Folder

| Program | Command | What It Demonstrates |
| :--- | :--- | :--- |
| **Core Tour** | `cargo run -p generics-and-traits` | Generics `<T>`, Traits, `Box<dyn Trait>`, and `'a` lifetimes |
| **💳 Payment Plugins** | `cargo run -p generics-and-traits --example payment_gateway_plugins` | Pluggable `CreditCard`, `DigitalWallet` & `BankWire` processors |
| **📈 Generic Stats Tracker** | `cargo run -p generics-and-traits --example generic_stats_tracker` | Generic `MetricWindow<T>` over `i32` & `f64` + lifetime log highlighter |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

### Exercise 1: Generic `Pair<T>` Swapper
Create `struct Pair<T> { left: T, right: T }` with a `fn swap(self) -> Pair<T>` method that flips `left` and `right` for *any* type `T`.

<details>
<summary>💡 View Solution</summary>

```rust
#[derive(Debug, PartialEq)]
struct Pair<T> {
    left: T,
    right: T,
}

impl<T> Pair<T> {
    fn swap(self) -> Pair<T> {
        Pair {
            left: self.right,
            right: self.left,
        }
    }
}
```
</details>

### Exercise 2: `Area` Trait for Shapes
Define `trait Area { fn area(&self) -> f64; }` and implement it for `Circle { radius: f64 }` and `Square { side: f64 }`.

<details>
<summary>💡 View Solution</summary>

```rust
trait Area {
    fn area(&self) -> f64;
}

struct Circle { radius: f64 }
struct Square { side: f64 }

impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}
```
</details>

### Exercise 3: Lifetime-Checked Prefix Picker
Write `fn starts_with_or_fallback<'a>(text: &'a str, prefix: &str, fallback: &'a str) -> &'a str`! Notice `prefix` does NOT even need `'a` because `prefix` is never returned!

<details>
<summary>💡 View Solution</summary>

```rust
fn starts_with_or_fallback<'a>(text: &'a str, prefix: &str, fallback: &'a str) -> &'a str {
    if text.starts_with(prefix) {
        text
    } else {
        fallback
    }
}
```
</details>

---

<div align="center">

[⬅️ Previous: 06 Error Handling](../06-error-handling/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 08 Iterators & Closures](../08-iterators-and-closures/README.md)

</div>
