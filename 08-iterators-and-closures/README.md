# ⚡ Module 08: Closures & Zero-Cost Iterators

<div align="center">

[⬅️ Previous: 07 Generics & Traits](../07-generics-and-traits/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 09 Modules, Cargo & Testing](../09-modules-cargo-and-testing/README.md)

![Level: Advanced](https://img.shields.io/badge/Level-Advanced-ff7b29?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-3%20Programs-f74c00?style=flat-square)

</div>

---

## ☕ Zero-Code Everyday Analogy: Sticky-Note Instructions & Lazy Conveyor Belts

1. 📝 **Closures (`|x| ...`) = A Quick Sticky-Note Recipe**  
   Writing a full `fn` function at the top of a file just to multiply a price by `1.20` is like printing an entire laminated manual for a 5-second task. A **closure** is a pocket-sized function written right where you need it (`|price| price * 1.20`) — and unlike regular `fn`s, it can automatically read variables sitting on your desk right next to it (*capturing the environment*)!
2. 🏭 **Iterators = A Lazy Factory Conveyor Belt**  
   Imagine a fruit-packing conveyor belt with 3 stations:
   - **Station 1 (`.filter`)**: Keep only apples heavier than 150g.
   - **Station 2 (`.map`)**: Wash and polish each kept apple.
   - **Station 3 (`.collect` / `.sum`)**: Pack into a shipping crate!
   
   In Rust, the belt is **100% lazy** — setting up Stations 1 and 2 uses **zero electricity** until someone turns on Station 3! And each apple travels straight from Station 1 -> 2 -> 3 in a single smooth motion without piling up wasteful intermediate baskets.

```mermaid
flowchart LR
    Data["🍎 [120, 180, 90, 210]"] --> Iter[".iter()"]
    Iter --> F[".filter(|&&w| w >= 150)\n(Keep 180, 210)"]
    F --> M[".map(|&w| w * 2)\n(Transform -> 360, 420)"]
    M --> C[".collect::&lt;Vec&lt;_&gt;&gt;()\n🟢 Belt turns ON here!"]
```

---

## 🌍 How Rust Compares to JavaScript & Python

```javascript
// 🟨 JavaScript: Clean to read, BUT allocates TWO extra arrays in Heap RAM!
const result = scores
  .filter((s) => s >= 70) // 📦 Allocates temporary Array #1
  .map((s) => s + 5);     // 📦 Allocates final Array #2
```

```python
# 🐍 Python: List comprehension is concise, but runs through an interpreted VM loop
result = [s + 5 for s in scores if s >= 70]
```

```rust
// 🦀 Rust: Reads cleanly AND compiles to the exact same machine code as a hand-tuned C loop!
let result: Vec<i32> = scores
    .iter()
    .filter(|&&s| s >= 70)
    .map(|&s| s + 5)
    .collect(); // ⚡ Only ONE allocation right at the end (or ZERO if you use `.sum()`!)
```

> [!IMPORTANT]
> This is what Rust engineers mean by **Zero-Cost Abstractions**: you don't have to write ugly index loops (`for (int i = 0; i < len; i++)`) to get top C-level hardware speed!

---

## 🔬 Concept-by-Concept & Line-by-Line Dissection

### 1️⃣ Closure Syntax: From Explicit to Pocket-Sized

Notice how vertical bars **`|...`** hold inputs (just like `(...)` in regular `fn`s):

```rust
fn add_one_fn(x: i32) -> i32 { x + 1 }          // Regular function
let add_one_v1 = |x: i32| -> i32 { x + 1 };     // Full closure with types
let add_one_v2 = |x| x + 1;                     // Concise closure (Rust infers types!)
```

#### How Closures Capture Nearby Variables (3 Modes)
- 👀 **Borrow Immutably (`Fn`)**: Default when the closure only *reads* a nearby variable (`let tax = 0.2; let calc = |p| p * tax;`).
- ✍️ **Borrow Mutably (`FnMut`)**: Automatic when the closure *updates* a nearby `mut` variable (`let mut count = 0; let mut tick = || count += 1;`).
- 🚚 **Take Ownership (`move`)**: Add `move |x| ...` to move variables *into* the closure (essential when spawning threads in Module 10!).

---

### 2️⃣ The Big 3 Ways to Start an Iterator (Crucial!)

| Starter Method | Yields | Original Collection Afterwards? | Best Used When... |
| :--- | :---: | :--- | :--- |
| **`.iter()`** | `&T` *(read-only reference)* | ✅ Still yours to reuse! | Inspecting, filtering, summing |
| **`.iter_mut()`** | `&mut T` *(editable reference)* | ✅ Still yours (with updated items!) | Modifying elements in place |
| **`.into_iter()`** | `T` *(owned value)* | ❌ Consumed / moved into pipeline | Transforming a collection into a new one |

---

### 3️⃣ Essential Adapters & Consumers Cheat Sheet

| Method | Kind | Plain-English Translation |
| :--- | :---: | :--- |
| **`.map(\|x\| ...)`** | Adapter | Transform every item `x` into something new |
| **`.filter(\|x\| ...)`** | Adapter | Keep only items where the test returns `true` |
| **`.filter_map(\|x\| ...)`** | Adapter | Filter + transform in one step (`Some(val)` kept, `None` skipped!) |
| **`.enumerate()`** | Adapter | Attach zero-based counter `(0, item), (1, item)...` |
| **`.zip(other)`** | Adapter | Pair two lists side-by-side `(a0, b0), (a1, b1)...` |
| **`.take(n)` / `.skip(n)`** | Adapter | Take first `n` items / skip first `n` items (pagination!) |
| **`.collect::<Vec<_>>()`** | Consumer | Gather results into a `Vec`, `String`, or `HashMap` *(the `::<...>` symbol is nicknamed the **Turbofish** 🐟!)* |
| **`.sum()` / `.product()`** | Consumer | Add or multiply all numbers together |
| **`.any(\|x\| ...)` / `.all(...)`** | Consumer | Returns `true` if *at least one* / *every* item matches (stops early!) |
| **`.fold(init, \|acc, x\| ...)`** | Consumer | Roll all items into custom accumulator `acc` starting from `init` |

---

## 💥 Common Beginner Mistakes & Friendly Compiler Fixes

### Mistake 1: Forgetting Iterators Are Lazy!
```rust
[1, 2, 3].iter().map(|x| println!("{x}")); // ⚠️ Warning: unused `Map` that must be used!
```
**Why nothing printed:** Nobody turned the conveyor belt on! Use a `for` loop (`for x in &nums { println!("{x}"); }`) for side effects, or end data pipelines with `.collect()` / `.sum()`.

### Mistake 2: `.collect()` Needs to Know What Container You Want!
```rust
let doubled = [1, 2, 3].iter().map(|x| x * 2).collect(); // ❌ Cannot infer type!
```
**Why:** `.collect()` is so powerful it can build a `Vec`, a `HashSet`, a `LinkedList`, or a `String`! Tell it which one either on the variable (`let doubled: Vec<_> = ...`) or with the turbofish (`.collect::<Vec<_>>()`).

---

## 🛠️ Hands-On Real-World Examples in This Folder

| Program | Command | What It Demonstrates |
| :--- | :--- | :--- |
| **Core Tour** | `cargo run -p iterators-and-closures` | Closures (`Fn`/`FnMut`), `.iter()`, `.filter_map()`, `.zip()`, `.fold()` |
| **🛍️ Store Filter Pipeline** | `cargo run -p iterators-and-closures --example ecommerce_product_filter` | Filtering products by stock/rating/price, promo closures & rankings |
| **📊 HTTP Log Analytics** | `cargo run -p iterators-and-closures --example server_log_analytics` | Parsing access logs with `.filter_map()`, 5xx rates & latency metrics |

---

## 🧩 Practice Exercises (Try First, Then Peek!)

### Exercise 1: Clean & Parse Price Tags with `.filter_map()`
Given `["$12", "free", "$30", "N/A", "$8"]`, strip the leading `'$'`, parse valid integers, and sum them (`50`) in a single iterator pipeline!

<details>
<summary>💡 View Solution</summary>

```rust
fn sum_dollar_tags(tags: &[&str]) -> u32 {
    tags.iter()
        .filter_map(|tag| tag.strip_prefix('$')?.parse::<u32>().ok())
        .sum()
}
```
</details>

### Exercise 2: Top 3 Highest Scores
Given a slice `&[45, 99, 72, 88, 91, 60]`, sort a cloned `Vec` descending and return the top 3 scores using `.into_iter().take(3).collect()`.

<details>
<summary>💡 View Solution</summary>

```rust
fn top_three(scores: &[i32]) -> Vec<i32> {
    let mut sorted = scores.to_vec();
    sorted.sort_by(|a, b| b.cmp(a));
    sorted.into_iter().take(3).collect()
}
```
</details>

### Exercise 3: Dot Product with `.zip()`
Compute the dot product of two equal-length slices `a` and `b` (`a[0]*b[0] + a[1]*b[1] + ...`) in one line without any `for` loop!

<details>
<summary>💡 View Solution</summary>

```rust
fn dot_product(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}
```
</details>

---

<div align="center">

[⬅️ Previous: 07 Generics & Traits](../07-generics-and-traits/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 09 Modules, Cargo & Testing](../09-modules-cargo-and-testing/README.md)

</div>
