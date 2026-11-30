// ============================================================================
// 🔐 Module 03: Ownership, Borrowing & Memory — 7-Part Guided Tour
//
// Run this tour:
//   cargo run -p ownership-and-memory
//
// Run unit tests:
//   cargo test -p ownership-and-memory
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  🔐 Module 03: Ownership, Borrowing & Slices (7-Part Tour)");
    println!("============================================================\n");

    part_1_scope_and_automatic_drop();
    part_2_stack_copy_vs_heap_move();
    part_3_explicit_deep_clone();
    part_4_shared_immutable_borrowing();
    part_5_exclusive_mutable_borrowing_and_nll();
    part_6_returning_and_transferring_ownership();
    part_7_zero_copy_slices();

    println!("🎉 Tour complete! Next, try the two real-world examples:");
    println!("   cargo run -p ownership-and-memory --example library_book_checkout");
    println!("   cargo run -p ownership-and-memory --example log_parser_slices");
}

// ----------------------------------------------------------------------------
// PART 1: Scope `{ ... }` & Automatic `Drop` Cleanup
// ----------------------------------------------------------------------------
fn part_1_scope_and_automatic_drop() {
    println!("--- 1️⃣ Scope & Automatic Cleanup (Drop) ---");

    {
        // `temporary_note` rents a storage locker on the Heap right here.
        let temporary_note = String::from("Confidential Launch Code: 7788");
        println!("  Inside inner block -> '{temporary_note}' is alive!");
    } // 🧹 Automatic `drop(temporary_note)` runs at this exact closing brace `}`!
      //    No garbage collector needed, and `temporary_note` cannot be used below.

    println!("  Outside inner block -> Heap locker was freed automatically!\n");
}

// ----------------------------------------------------------------------------
// PART 2: Stack `Copy` Types vs. Heap `Move` Types
// ----------------------------------------------------------------------------
fn part_2_stack_copy_vs_heap_move() {
    println!("--- 2️⃣ Stack `Copy` vs. Heap `Move` ---");

    // 🧥 Coat-Pocket (Stack) types have a tiny, fixed size known at compile time.
    // Integers (`i32`), booleans (`bool`), floats (`f64`), and characters (`char`)
    // implement the `Copy` trait: assigning `=` copies the bits effortlessly.
    let house_key: i32 = 42;
    let spare_house_key = house_key; // Both remain 100% valid!
    let is_locked: bool = true;
    let status_copy = is_locked;
    let grade: char = 'A';
    let grade_copy = grade;
    println!(
        "  Stack Copy -> house_key={house_key}, spare={spare_house_key}, \
         locked={status_copy}, grade={grade_copy}"
    );

    // 🗄️ Storage-Locker (Heap) types can grow dynamically at runtime.
    // Copying a locker key card blindly would cause a double-free crash when both
    // owners go out of scope, so Rust MOVES ownership to the new variable!
    let car_owner_1 = String::from("1967 Mustang");
    let car_owner_2 = car_owner_1; // 🚚 Ownership moves to `car_owner_2`!
                                   // Uncommenting `println!("{car_owner_1}");` triggers `error[E0382]`.
    println!("  Heap Move  -> car_owner_2 now solely owns '{car_owner_2}'");

    let cart_v1 = vec![10, 20, 30];
    let cart_v2 = cart_v1; // 🚚 `Vec<i32>` also lives on the Heap, so it moves too!
    println!("  Heap Move  -> cart_v2 now solely owns {cart_v2:?}\n");
}

// ----------------------------------------------------------------------------
// PART 3: Explicit Deep Copy with `.clone()`
// ----------------------------------------------------------------------------
fn part_3_explicit_deep_clone() {
    println!("--- 3️⃣ Explicit Deep Copy with `.clone()` ---");

    // In Rust, expensive Heap allocations are NEVER hidden behind `=`.
    // When you genuinely want a second independent locker on the Heap, call `.clone()`.
    let master_recipe = String::from("Sourdough Starter");
    let mut friend_recipe = master_recipe.clone();
    friend_recipe.push_str(" + Rosemary");

    println!("  Original locker -> '{master_recipe}' (untouched!)");
    println!("  Cloned locker   -> '{friend_recipe}' (independent copy!)\n");
}

// ----------------------------------------------------------------------------
// PART 4: Shared / Immutable Borrowing (`&T`)
// ----------------------------------------------------------------------------
fn part_4_shared_immutable_borrowing() {
    println!("--- 4️⃣ Shared Read-Only Borrowing (`&T`) ---");

    let manuscript = String::from("Rust Memory Safety in Plain English");

    // Passing `&manuscript` lends a read-only view instead of giving away ownership!
    let word_total = count_words(&manuscript);
    println!("  Borrowed by function -> '{manuscript}' has {word_total} words and is STILL ours!");

    // Multiple shared readers (`&T`) can inspect the exact same value simultaneously:
    let reader_one = &manuscript;
    let reader_two = &manuscript;
    println!("  Simultaneous readers -> [{reader_one}] & [{reader_two}]\n");
}

// ----------------------------------------------------------------------------
// PART 5: Exclusive Mutable Borrowing (`&mut T`) & Non-Lexical Lifetimes (NLL)
// ----------------------------------------------------------------------------
fn part_5_exclusive_mutable_borrowing_and_nll() {
    println!("--- 5️⃣ Exclusive Mutable Borrowing (`&mut T`) & NLL ---");

    let mut document = String::from("Draft v1");

    // Step A: Multiple readers look at `document`.
    let viewer_a = &document;
    let viewer_b = &document;
    println!("  Before edit (2 readers) -> '{viewer_a}' | '{viewer_b}'");
    // ✨ Non-Lexical Lifetimes (NLL): `viewer_a` and `viewer_b` are never used
    //    again after the line above, so their read borrows end RIGHT HERE!

    // Step B: Now we can safely take ONE exclusive mutable reference (`&mut document`).
    append_approval_badge(&mut document);
    println!("  After exclusive `&mut`  -> '{document}'\n");
}

// ----------------------------------------------------------------------------
// PART 6: Returning & Transferring Ownership from Functions
// ----------------------------------------------------------------------------
fn part_6_returning_and_transferring_ownership() {
    println!("--- 6️⃣ Returning & Transferring Ownership ---");

    // Functions can mint a brand-new `String` on the Heap and hand the locker key
    // directly to the caller (no dangling references!).
    let badge = mint_welcome_badge("Ada");
    println!("  Minted & moved to main  -> '{badge}'");

    // Functions can also take ownership, transform the value, and give ownership back:
    let upgraded_badge = promote_to_vip(badge);
    // `badge` was moved into `promote_to_vip`, and `upgraded_badge` owns the result!
    println!("  Transformed ownership   -> '{upgraded_badge}'\n");
}

// ----------------------------------------------------------------------------
// PART 7: Zero-Copy Slices (`&str` and `&[i32]`)
// ----------------------------------------------------------------------------
fn part_7_zero_copy_slices() {
    println!("--- 7️⃣ Zero-Copy Slices (`&str` & `&[i32]`) ---");

    // A slice is a lightweight `(pointer, length)` window into existing memory.
    // Notice how `extract_first_word` accepts BOTH `&String` and `"literal"` because
    // its parameter is `&str` instead of `&String`!
    let owned_sentence = String::from("Ferris loves safe memory");
    let literal_sentence = "Borrowing beats crashing";

    let first_a = extract_first_word(&owned_sentence);
    let first_b = extract_first_word(literal_sentence);
    println!("  &str from &String  -> '{first_a}' (0 bytes allocated!)");
    println!("  &str from literal  -> '{first_b}' (0 bytes allocated!)");

    // Slices work on arrays and Vecs too (`&[i32]`):
    let hourly_temps = [16, 19, 23, 25, 22, 18];
    let afternoon_peak: &[i32] = &hourly_temps[2..5];
    let peak_sum = sum_slice(afternoon_peak);
    println!("  &[i32] slice [2..5] -> {afternoon_peak:?} (sum = {peak_sum})\n");
}

// ============================================================================
// 🔧 Helper Functions Used in the Tour
// ============================================================================

/// Counts whitespace-separated words by borrowing a `&str` slice (never takes ownership).
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Appends an approval stamp in-place via an exclusive mutable reference (`&mut String`).
pub fn append_approval_badge(doc: &mut String) {
    doc.push_str(" [APPROVED ✅]");
}

/// Creates a new `String` on the Heap and moves ownership out to the caller.
pub fn mint_welcome_badge(username: &str) -> String {
    format!("🦀 Welcome aboard, {username}!")
}

/// Takes ownership of `badge`, mutates its Heap buffer directly, and returns ownership.
pub fn promote_to_vip(mut badge: String) -> String {
    badge.push_str(" ⭐ VIP");
    badge
}

/// Returns a zero-copy `&str` window covering everything up to the first `' '`.
pub fn extract_first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(space_byte_idx) => &text[..space_byte_idx],
        None => text,
    }
}

/// Sums any contiguous slice of `i32` values (`&[i32]` accepts arrays, Vecs, or sub-slices!).
pub fn sum_slice(values: &[i32]) -> i32 {
    let mut total = 0;
    for &num in values {
        total += num;
    }
    total
}

// ============================================================================
// 🧪 Unit Tests
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_words_keeps_caller_owner() {
        let book = String::from("One two three four");
        assert_eq!(count_words(&book), 4);
        // `book` is still valid because we only passed `&book`!
        assert_eq!(book, "One two three four");
    }

    #[test]
    fn test_append_approval_badge_mutates_in_place() {
        let mut proposal = String::from("Budget Plan");
        append_approval_badge(&mut proposal);
        assert_eq!(proposal, "Budget Plan [APPROVED ✅]");
    }

    #[test]
    fn test_ownership_creation_and_promotion() {
        let badge = mint_welcome_badge("Grace");
        let vip = promote_to_vip(badge);
        assert_eq!(vip, "🦀 Welcome aboard, Grace! ⭐ VIP");
    }

    #[test]
    fn test_extract_first_word_on_owned_and_literal() {
        let owned = String::from("Ownership prevents bugs");
        assert_eq!(extract_first_word(&owned), "Ownership");
        assert_eq!(extract_first_word("SingleWord"), "SingleWord");
        assert_eq!(extract_first_word(""), "");
    }

    #[test]
    fn test_sum_slice_from_array_and_vec() {
        let arr = [5, 10, 15, 20];
        let vec_data = vec![100, 200, 300];
        assert_eq!(sum_slice(&arr[1..3]), 25);
        assert_eq!(sum_slice(&vec_data), 600);
    }
}
