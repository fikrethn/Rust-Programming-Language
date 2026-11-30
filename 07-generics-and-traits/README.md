# 🧬 Module 07: Generics, Traits & Lifetimes

<div align="center">

[⬅️ Previous: 06 Error Handling](../06-error-handling/README.md) • [🏠 Home](../README.md) • [➡️ Next: 08 Iterators & Closures](../08-iterators-and-closures/README.md)

![Level: Intermediate](https://img.shields.io/badge/Level-Intermediate-ffb347?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-cargo%20run-f74c00?style=flat-square)

</div>

---

## 🧩 1. Generics (`<T>`): Write Once, Run on Any Type — At Full Speed!

Imagine writing `max_i32`, `max_f64`, and `max_char` separately — painful! **Generics** let you use a placeholder type `<T>` so one function or struct works across many types.

```rust
struct Pair<T> {
    first: T,
    second: T,
}
```

> [!TIP]
> **Zero Runtime Overhead (*Monomorphization*):** When you compile `Pair<i32>` and `Pair<f64>`, Rust stamps out specialized machine code for each type behind the scenes. You get clean reusable code **with zero performance penalty**!

---

## 🦸 2. Traits: Shared Superpowers (Interfaces)

A **`trait`** defines a shared capability that completely different structs can implement (similar to *interfaces* in TypeScript/Java or *protocols* in Swift).

```mermaid
flowchart TB
    Trait["⚡ trait Summarizable\nfn headline(&self) -> String"]
    Article["📰 struct NewsArticle"] -. "impl Summarizable" .-> Trait
    Tweet["🐦 struct ShortPost"] -. "impl Summarizable" .-> Trait
    Model["🤖 struct ModelCard"] -. "impl Summarizable" .-> Trait
```

```rust
trait Summarizable {
    fn headline(&self) -> String;
}

// Accept ANY type that implements `Summarizable`!
fn print_digest(item: &impl Summarizable) {
    println!("📢 {}", item.headline());
}
```

---

## ⏳ 3. Lifetimes (`'a`): Keeping References Valid

Remember Borrowing (`&`) from Module 03? What if a function borrows **two** strings and returns a reference to the longer one? How does Rust know the returned reference won't outlive the input strings?

We add a tiny label **`'a`** (*lifetime annotation*) telling the compiler: *"The returned reference lives at least as long as the shorter-lived of `x` and `y`."*

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

> [!NOTE]
> Lifetimes **never** change how long a variable lives at runtime — they simply connect inputs and outputs on paper so the compiler can prove there are zero dangling pointers!

---

## ▶️ Run the Code in This Folder

Open [`src/main.rs`](./src/main.rs) and run:

```bash
cd 07-generics-and-traits
cargo run
```

---

## 🧪 Mini Practice Challenges

1. Create a `PodcastEpisode` struct and implement `Summarizable` for it.
2. Add a default method `preview(&self) -> String` on `Summarizable` that calls `self.headline()`.

---

<div align="center">

[⬅️ Previous: 06 Error Handling](../06-error-handling/README.md) • [🏠 Home](../README.md) • [➡️ Next: 08 Iterators & Closures](../08-iterators-and-closures/README.md)

</div>
