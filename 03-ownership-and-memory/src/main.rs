// ============================================================================
// Module 03: Ownership, Borrowing & Memory
// Run this file with: cargo run -p ownership-and-memory
// ============================================================================

fn main() {
    println!("=== 🔐 Module 03: Ownership, Borrowing & Slices ===\n");

    // 1. Stack types implement `Copy` automatically
    let a = 100;
    let b = a; // `a` is cheaply copied; both `a` and `b` stay valid!
    println!("Stack Copy -> a = {a}, b = {b}");

    // 2. Heap types (`String`) MOVE ownership by default
    let model_v1 = String::from("Rust-LLM-7B");
    let model_v2 = model_v1; // Ownership moves from `model_v1` to `model_v2`
                             // Using `model_v1` here would fail to compile — preventing double-free bugs!
    println!("Moved Heap String -> model_v2 owns '{model_v2}'");

    // 3. Explicit `.clone()` when you genuinely want two separate heap copies
    let backup_model = model_v2.clone();
    println!("Cloned Heap String -> original: '{model_v2}', backup: '{backup_model}'\n");

    // 4. Immutable Borrowing (`&T`): read without taking ownership!
    let byte_count = count_bytes(&model_v2);
    println!("Borrowed read -> '{model_v2}' is still ours and has {byte_count} bytes.");

    // 5. Mutable Borrowing (`&mut T`): exclusive permission to modify in-place
    let mut prompt = String::from("Explain ownership");
    add_polite_suffix(&mut prompt);
    println!("Mutably borrowed & updated -> '{prompt}'\n");

    // 6. Zero-copy Slices (`&str` and `&[i32]`)
    let first = extract_first_word(&prompt);
    println!("String slice (zero allocation) -> First word is '{first}'");

    let dataset = [10, 20, 30, 40, 50];
    let middle_window: &[i32] = &dataset[1..4];
    println!("Array slice [1..4] -> {middle_window:?}");
}

/// Borrows a `String` immutably (`&str` accepts both `&String` and string literals!).
fn count_bytes(text: &str) -> usize {
    text.len()
}

/// Borrows a `String` mutably so it can modify the caller's string directly.
fn add_polite_suffix(text: &mut String) {
    text.push_str(" like I'm five, please! 🦀");
}

/// Returns a zero-copy view (`&str`) pointing into the original string.
fn extract_first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(space_idx) => &s[..space_idx],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_first_word() {
        assert_eq!(extract_first_word("Rust rocks"), "Rust");
        assert_eq!(extract_first_word("SingleWord"), "SingleWord");
    }

    #[test]
    fn test_mutable_borrow() {
        let mut s = String::from("Hi");
        add_polite_suffix(&mut s);
        assert!(s.ends_with("🦀"));
    }
}
