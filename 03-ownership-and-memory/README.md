# 🔐 Module 03: Ownership, Borrowing & Memory (Rust's Superpower!)

<div align="center">

[⬅️ Previous: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 04 Structs & Enums](../04-structs-and-enums/README.md)

![Level: Core Rust](https://img.shields.io/badge/Level-Absolute%20Beginner-f74c00?style=flat-square)
![Zero GC](https://img.shields.io/badge/Memory-Zero%20Garbage%20Collector-2ea44f?style=flat-square)
![Code](https://img.shields.io/badge/Runnable-3%20Programs%20%2B%20Tests-0969da?style=flat-square)

</div>

---

## 👋 Welcome! Never Managed Computer Memory Before? Start Here!

If you have never written a line of code before—or if you come from Python or JavaScript where memory is hidden behind the curtain—take a deep breath. **Ownership** has a reputation for being "different," yet the core idea comes straight from everyday life. By the end of this chapter, you will understand *how computers store data* better than many experienced programmers!

---

## ☕ Zero-Code Everyday Analogy: Coat Pockets, Storage Lockers & Car Keys

### 🧠 First: What Does Computer RAM Actually Do?
When you open an app on your laptop or phone, the computer needs a fast scratchpad to remember numbers, usernames, and messages while the program runs. That scratchpad is **RAM** (*Random Access Memory*)—imagine a giant wall of billions of tiny numbered mailboxes, where each box holds 1 byte.

Every program divides its RAM workspace into two neighborhoods: the **Stack** and the **Heap**.

### 🧥 Coat Pocket (The Stack) vs. 🗄️ Rented Storage Locker (The Heap)

| Memory Area | Everyday Analogy | What Goes Inside? | Speed & Effort |
| :--- | :--- | :--- | :--- |
| **🥞 The Stack** | **Your Coat Pocket** | Tiny items whose exact size is known before you leave home: a house number (`42`), a light switch (`true`), a single letter (`'A'`). | ⚡ **Instant!** Grabbing or duplicating a slip of paper in your pocket takes virtually zero effort. |
| **🏢 The Heap** | **A Rented Storage Locker** | Items that can grow, shrink, or change size while the program runs: a user's chat message (`String`) or a shopping cart (`Vec`). | 🔑 **Key-Based!** The warehouse manager finds an empty locker big enough for your stuff and hands you a small **locker key card** (memory address) to keep in your **Coat Pocket**! |

> [!TIP]
> Notice the secret connection: even when your giant book collection lives in a **Storage Locker (Heap)**, the tiny **key card** telling you *which locker it is in, how full it is, and its capacity* sits right inside your **Coat Pocket (Stack)**!

### 💥 Why Blindly Copying Locker Keys in C/C++ Causes Disasters

Suppose you rent Locker #500 for your book collection, and you make a cheap plastic duplicate of the locker key card for your roommate:
1. **💥 Double-Free Crash (Returning the Same Key Twice):** At 5:00 PM, you empty Locker #500 and surrender the key to the front desk. At 5:05 PM, your roommate—holding the duplicate key—tries to surrender Locker #500 *again*! By then, a stranger may have rented Locker #500, and your roommate accidentally wipes out the stranger's belongings!
2. **👻 Use-After-Free Bug (Entering an Emptied Locker):** You surrender Locker #500 at noon, and at 1:00 PM your roommate unlocks Locker #500 with their old duplicate key and reads whatever secret files the *new* tenant put inside!

### 🚗 Rust's Solution: Physical Car Keys vs. Lend-a-Spare-View

Rust prevents both disasters before your program ever runs by treating Heap values like a **physical car**:
- **🚚 Move (Signing Over the Title & Handing Over the Keys):** If you give your car to Alice (`let alice_car = my_car;`), **you no longer have a car**. Rust immediately crosses `my_car` off its list so you cannot drive it or scrap it twice!
- **🧬 Clone (Buying a Brand-New Identical Car):** If both you and Alice genuinely want your own independent cars, you call `.clone()`. Now there are **two separate cars** in two separate parking spaces.
- **🤝 Borrow (Lending a Temporary Pass):** Most of the time, your mechanic or friend doesn't need *legal ownership* of your car—they just need to inspect the mileage (`&my_car`) or tune the engine (`&mut my_car`) and hand it right back!

---

## 🌍 How Python/JS/Java vs. C/C++ vs. Rust Handle Memory

| Feature | 🐍 Python / JS / Java | ⚙️ C / C++ | 🦀 Rust |
| :--- | :--- | :--- | :--- |
| **Who cleans up RAM?** | Background **Garbage Collector (GC)** scans RAM while your app runs | **You** manually call `free()` / `delete` (or hope you used smart pointers everywhere) | **Compiler** inserts exact cleanup automatically at the closing `}` |
| **Runtime pause / overhead** | Periodic GC pauses & extra RAM overhead | Zero GC overhead | **Zero GC overhead** (as fast as C/C++) |
| **`b = a` on a list/string** | **Silent Alias!** Both `a` and `b` point to the *same* list! | Raw pointer copy risks double-free; `std::string` silently deep-copies | **Explicit Move!** `a` retires immediately; no hidden copies or surprise mutations |
| **Memory safety guarantee** | Safe from crashes, vulnerable to surprise shared mutation | ❌ One mistake = security vulnerability or segfault | ✅ **100% guaranteed at compile time** |

Look at the silent trap in Python or JavaScript that trips up beginners every day:

```python
# 🐍 PYTHON: Silent Shared Aliasing!
a = [1, 2]
b = a          # Looks like a copy... actually points `b` at the EXACT SAME list!
b.append(99)
print(a)       # 😱 Prints [1, 2, 99]! `b` mutated `a` behind your back!
```

```cpp
// ⚙️ C++: Manual Cleanup Footgun!
int* a = new int[2]{1, 2};
int* b = a;    // Two raw pointers holding keys to the SAME locker!
delete[] a;    // Locker surrendered...
// b[0] = 99;  // 💥 USE-AFTER-FREE! Undefined behavior / security exploit!
```

```rust
// 🦀 RUST: Crystal-Clear Intent — Zero Surprises!
let a = vec![1, 2];
let b = a;             // 🚚 Ownership MOVES to `b`. `a` is retired at compile time!
// println!("{a:?}");  // 🛑 Compiler catches this instantly!
let mut c = b.clone(); // 🧬 Want a separate independent list? Ask explicitly with `.clone()`!
c.push(99);            // `b` is still [1, 2], `c` is [1, 2, 99]. Zero surprises!
```

---

## 🔬 Step-by-Step Line-by-Line Dissection

### 1️⃣ The 3 Golden Rules of Ownership & Scope (`{ ... }`)

Memorize these three short sentences—they power all of Rust:
1. **Every value in Rust has a variable called its *owner*.**
2. **There can only be ONE owner at a time.**
3. **When the owner goes out of scope (`}`), the value is dropped (freed) automatically!**

```rust
fn main() {
    {                                      // 👈 Inner scope opens
        let note = String::from("Secret"); // 📦 Locker rented on the Heap; `note` owns it
        println!("Inside block: {note}");  // ✅ `note` is valid here
    }                                      // 🧹 Closing `}`! Rust automatically calls `drop(note)`
                                           //    and returns the Heap memory right here!
    // println!("{note}");                 // ❌ Error: `note` no longer exists!
}
```

> [!NOTE]
> You never call `free()` or wait for a Garbage Collector. The exact line with `}` is where Rust cleans up the locker!

---

### 2️⃣ Stack `Copy` Types vs. Heap `Move` Types

Why does `let y = x;` keep `x` alive when `x` is `42`, yet retire `s1` when `s1` is `String::from("Hi")`?

```mermaid
flowchart LR
    subgraph StackCopy["🧥 Stack Copy: let y = x (i32)"]
        X["x: 42 ✅"] -.->|"8-nanosecond bit copy"| Y["y: 42 ✅"]
    end

    subgraph HeapMove["🗄️ Heap Move: let s2 = s1 (String)"]
        S1["s1 (retired ❌)"] -.->|"Key handed over"| S2["s2 (sole owner ✅)"]
        S2 --> Locker["Heap Locker: 'Hi'"]
    end
```

```rust
// 🧥 STACK TYPES (`Copy` trait): Tiny, fixed-size values in your coat pocket
let price: i32 = 25;
let sale_price = price;     // Duplicating 4 bytes is instant -> BOTH stay valid!
println!("{price} and {sale_price}"); // ✅ Works! Same for bool, f64, char, and tuples of Copy types like (i32, bool).

// 🗄️ HEAP TYPES (`Move` semantics): Growable values in a storage locker
let s1 = String::from("Hi");
let s2 = s1;                // 🚚 Locker key MOVES to `s2`! `s1` is marked inactive.
println!("{s2}");           // ✅ Only `s2` owns the locker, so it gets freed ONCE at `}`.

// 🧬 EXPLICIT CLONE: Renting a second locker and photocopying every page
let s3 = s2.clone();        // Allocates fresh Heap memory so `s2` and `s3` each own their own locker!
println!("{s2} and {s3}");  // ✅ Both valid!
```

---

### 3️⃣ Passing Values to Functions: `consume(s)` vs. `inspect(&s)`

Passing a variable into a function works **identically** to assigning it with `=`:
- Passing `String` by value (`s: String`) **moves** ownership into the function—when the function ends (`}`), the `String` is dropped!
- Passing a reference (`s: &String` or `s: &str`) **borrows** it—when the function ends, you still own your `String`!

```rust
fn main() {
    let ticket = String::from("VIP-001");

    inspect(&ticket);        // 👀 Lend a read-only view (`&`) -> `ticket` stays ours!
    println!("Still holding {ticket}!"); // ✅ Works!

    consume(ticket);         // 🚚 Hand over ownership -> `consume` shreds the ticket at its `}`!
    // println!("{ticket}"); // ❌ `ticket` was moved into `consume`!
}

fn inspect(code: &str) {
    println!("Scanning ticket: {code}");
} // `code` was just a temporary view; nothing is dropped!

fn consume(code: String) {
    println!("Using and shredding ticket: {code}");
} // 🧹 `code` owns the String, so its Heap memory is freed right here!
```

---

### 4️⃣ Borrowing (`&T` vs `&mut T`) — The Google Docs / Library Book Rule

Imagine collaborating on a **Google Doc** (or checking out a rare **Library Book**):
- 👀 **Shared Read-Only (`&T`)**: **Unlimited** people can read the document at the exact same moment—as long as nobody is changing the words underneath their eyes!
- ✍️ **Exclusive Mutable (`&mut T`)**: **Only ONE** person can hold the editing pen at a time, and while they are editing, **nobody else can even read**!

```mermaid
flowchart TD
    Owner["📄 Owner: mut doc = String"] --> Choice{"How do you borrow it?"}
    Choice -->|"Shared Read (&doc)"| Readers["👀 r1 = &doc, r2 = &doc, r3 = &doc (Unlimited Readers ✅)"]
    Choice -->|"Exclusive Edit (&mut doc)"| Writer["✍️ editor = &mut doc (1 Writer, 0 Other Readers ✅)"]
    Readers -.->|"❌ Cannot mix simultaneously!"| Writer
```

#### ✨ Non-Lexical Lifetimes (NLL): Readers Finish After Their Last Use!

Modern Rust is smart! A borrow does **not** stay locked until the end of `{ ... }`—it ends the exact moment you stop using that reference:

```rust
fn main() {
    let mut book = String::from("Chapter 1");

    let reader_a = &book;                         // 👀 Shared borrow #1 starts
    let reader_b = &book;                         // 👀 Shared borrow #2 starts
    println!("Readers see: {reader_a}, {reader_b}");
    // 🎉 `reader_a` and `reader_b` are NEVER used again below this line!
    // Rust automatically ends both read borrows right here!

    let editor = &mut book;                       // ✍️ Exclusive mutable borrow is now 100% legal!
    editor.push_str(" + Chapter 2");
    println!("Updated book: {editor}");
}
```

> [!IMPORTANT]
> This single rule (**Many Readers XOR One Writer**) mathematically **eliminates data races** at compile time—preventing crashes that haunt multi-threaded servers in other languages!

---

### 5️⃣ Slices (`&str` & `&[T]`): Zero-Copy Window Views

What if you have a 10-megabyte log file in a `String` and want to check the first 5 characters? Copying bytes into a brand-new `String` wastes time and RAM. Instead, Rust gives you a **slice**—a lightweight glass window (`pointer + length`) looking directly at a range `[start..end]` of existing memory!

```rust
let greeting = String::from("Hello, Rustaceans!");

let hello: &str = &greeting[0..5];   // 🪟 Views bytes 0, 1, 2, 3, 4 -> "Hello" (ZERO Heap allocation!)
let rust: &str  = &greeting[7..11];  // 🪟 Views bytes 7, 8, 9, 10   -> "Rust"

let temps: [i32; 5] = [18, 21, 24, 22, 19];
let midday: &[i32]  = &temps[1..4];  // 🪟 Views [21, 24, 22] inside `temps`!
```

#### 💡 Golden Rule: Why Functions Should Take `&str` Instead of `&String`

| Function Signature | Accepts `&String`? | Accepts `"literal"`? | Accepts `&s[0..5]` Slice? | Verdict |
| :--- | :---: | :---: | :---: | :--- |
| `fn greet(name: &String)` | ✅ Yes | ❌ **No!** | ❌ **No!** | 🚫 Too restrictive! |
| `fn greet(name: &str)` | ✅ **Yes!** (auto-converts) | ✅ **Yes!** | ✅ **Yes!** | 🏆 **Always prefer `&str`!** |

Because Rust automatically converts `&String` into `&str` (*deref coercion*), writing `fn greet(name: &str)` lets callers pass *any* string source effortlessly!

---

## 💥 4 Classic Beginner Borrow-Checker Mistakes & Plain-English Fixes

When the Rust compiler stops you, it is acting like a friendly co-pilot catching a bug *before* takeoff. Here are the 4 errors every Rust learner meets first—and how to fix each in 5 seconds!

### Mistake 1: Using a `String` After Moving It (`error[E0382]`)
```rust
// ❌ BROKEN:
let name = String::from("Ferris");
let badge = name;            // Ownership moved to `badge`!
println!("Hello, {name}!");  // error[E0382]: borrow of moved value: `name`
```
```rust
// ✅ FIX: Borrow with `&` if you just want to read, or `.clone()` if you need two independent Strings!
let name = String::from("Ferris");
let badge = &name;           // Just borrow a view! (Or `name.clone()` for an owned copy)
println!("Hello, {name}! Badge: {badge}");
```

### Mistake 2: Mutating While Holding a Read Reference (`error[E0502]`)
```rust
// ❌ BROKEN:
let mut cart = String::from("Apples");
let preview = &cart;          // 👀 `preview` is holding a read lock on `cart`...
cart.push_str(", Bananas");   // ❌ error[E0502]: cannot borrow `cart` as mutable while borrowed as immutable!
println!("{preview}");        // ...because `preview` is still read down here!
```
```rust
// ✅ FIX: Finish reading BEFORE you start mutating!
let mut cart = String::from("Apples");
let preview = &cart;
println!("{preview}");        // 👀 `preview` finishes its job right here!
cart.push_str(", Bananas");   // ✍️ Now mutating `cart` is completely safe!
```

### Mistake 3: Returning a Dangling Reference to a Local Variable (`error[E0106]` / `E0515`)
```rust
// ❌ BROKEN:
fn make_greeting() -> &str {
    let text = String::from("Welcome!");
    &text // ❌ `text` is destroyed at `}`! Returning `&text` would point to an empty locker!
}
```
```rust
// ✅ FIX: Return the owned `String` directly so ownership moves safely to the caller!
fn make_greeting() -> String {
    String::from("Welcome!") // ✅ Locker key is handed cleanly to whoever called `make_greeting()`!
}
```

### Mistake 4: Slicing Multi-Byte UTF-8 Emoji Mid-Character (Runtime Panic!)
In Rust, string slices `[start..end]` index **bytes**, not characters. Standard English ASCII letters take `1 byte`, while `"🦀"` takes **`4 bytes`** in UTF-8!
```rust
// ❌ BROKEN (panics at runtime!):
let crab = "🦀 Rust";
// let bad = &crab[0..1]; // 💥 PANIC! Byte index 1 is inside `'🦀'` (bytes 0..4)!
```
```rust
// ✅ FIX: Slice on full character boundaries (`0..4`), or iterate safely with `.chars()`!
let crab = "🦀 Rust";
let emoji = &crab[0..4];                       // ✅ Full 4-byte crab: "🦀"
let first_char = crab.chars().next().unwrap(); // ✅ Safe regardless of byte length: '🦀'
println!("{emoji} / {first_char}");
```

> [!WARNING]
> Whenever slicing user-supplied text (names with accents like `"José"`, emojis, or CJK text), prefer `.chars()`, `.split_whitespace()`, or `.find(...)` instead of hardcoded byte numbers like `[0..3]`!

---

## 🛠️ Hands-On Examples in This Folder

Explore and run all three heavily commented programs included in this chapter:

| File | Real-World Scenario | Command to Run |
| :--- | :--- | :--- |
| [`src/main.rs`](./src/main.rs) | **7-Part Guided Tour:** Scope `Drop`, `Copy` vs `Move`, `.clone()`, `&T`, `&mut T`, returning ownership, and slices. | `cargo run -p ownership-and-memory` |
| [`examples/library_book_checkout.rs`](./examples/library_book_checkout.rs) | **Public Library Simulation:** Branch book transfers (`Move`), multi-patron reading (`&`), restoration stamps (`&mut`), and catalog slices. | `cargo run -p ownership-and-memory --example library_book_checkout` |
| [`examples/log_parser_slices.rs`](./examples/log_parser_slices.rs) | **Zero-Copy Server Log Parser:** Splits raw server logs into `(timestamp, level, service, message)` with zero Heap allocations + token redaction. | `cargo run -p ownership-and-memory --example log_parser_slices` |

Run every unit test across the chapter and examples with:

```bash
cargo test -p ownership-and-memory --all-targets
```

---

## 🧩 Practice Exercises (Try Before Peeking!)

### Exercise 1: Stamp a Passport Without Stealing It (`&mut String`)
Write a function `stamp_passport(passport: &mut String, country: &str)` that appends `" -> [Visited: <country>]"` to the caller's `String` **without** taking ownership so the traveler still holds their passport afterward.

<details>
<summary>💡 View Solution</summary>

```rust
fn stamp_passport(passport: &mut String, country: &str) {
    passport.push_str(" -> [Visited: ");
    passport.push_str(country);
    passport.push(']');
}

fn main() {
    let mut my_passport = String::from("Holder: Maya");
    stamp_passport(&mut my_passport, "Japan");
    stamp_passport(&mut my_passport, "Norway");
    println!("{my_passport}");
    // Prints: Holder: Maya -> [Visited: Japan] -> [Visited: Norway]
}
```
</details>

### Exercise 2: Fix the Borrow-Checker Quarrel
Why does this snippet fail to compile, and how can you fix it **without** calling `.clone()`?
```rust
fn main() {
    let mut playlist = String::from("Track 1");
    let now_playing = &playlist;
    playlist.push_str(", Track 2");
    println!("Now playing: {now_playing}");
}
```

<details>
<summary>💡 View Solution</summary>

`now_playing` holds a shared read borrow (`&playlist`) across `playlist.push_str(...)`, violating the **Many Readers XOR One Writer** rule (`push_str` might even reallocate `playlist` into a bigger Heap locker, leaving `now_playing` pointing at freed RAM!). Finish printing `now_playing` **before** mutating `playlist`:

```rust
fn main() {
    let mut playlist = String::from("Track 1");
    let now_playing = &playlist;
    println!("Now playing: {now_playing}"); // ✅ Read borrow ends right here!

    playlist.push_str(", Track 2");         // ✅ Exclusive mutation is now 100% safe!
    println!("Updated playlist: {playlist}");
}
```
</details>

### Exercise 3: Zero-Copy Email Domain Extractor (`&str`)
Write `extract_domain(email: &str) -> &str` that returns everything **after** the `'@'` character as a `&str` slice (or `""` if `'@'` is missing), using **zero** `String` allocations!

<details>
<summary>💡 View Solution</summary>

```rust
fn extract_domain(email: &str) -> &str {
    match email.find('@') {
        Some(at_index) => &email[at_index + 1..], // '@' is 1 ASCII byte, so +1 starts right after '@'
        None => "",
    }
}

fn main() {
    let user = String::from("ferris@rust-lang.org");
    assert_eq!(extract_domain(&user), "rust-lang.org");
    assert_eq!(extract_domain("not-an-email"), "");
}
```
</details>

---

<div align="center">

[⬅️ Previous: 02 Control Flow & Functions](../02-control-flow-and-functions/README.md) • [🏠 Home](../README.md) • [📖 Symbol Glossary](../GLOSSARY.md) • [➡️ Next: 04 Structs & Enums](../04-structs-and-enums/README.md)

</div>
