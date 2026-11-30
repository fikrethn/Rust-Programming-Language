// ============================================================================
// 📚 Real-World Example 1: Public Library Book Checkout Simulation
//
// Run this simulation:
//   cargo run -p ownership-and-memory --example library_book_checkout
//
// Run its unit tests:
//   cargo test -p ownership-and-memory --example library_book_checkout
// ============================================================================
//
// Imagine how a real neighborhood public library manages rare hardcover books:
//   1. Purchasing a book           -> Creating Ownership (`String` on the Heap)
//   2. Permanent branch transfer   -> `Move` (old branch no longer holds the book!)
//   3. Ordering a second edition   -> `.clone()` (two physical books on two shelves)
//   4. Reading room table          -> Shared Borrow (`&str` — 3 patrons read at once!)
//   5. Bookbinding restoration     -> Exclusive Mutable Borrow (`&mut String`)
//   6. Catalog teaser & shelf view -> Zero-Copy Slices (`&str` & `&[String]`)
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  📚 Downtown Public Library — Ownership & Borrowing Demo");
    println!("============================================================\n");

    // ------------------------------------------------------------------------
    // 1. PURCHASING A BOOK (Creating Ownership)
    // ------------------------------------------------------------------------
    // Downtown Branch buys a physical book. `rare_atlas` is the sole owner!
    let rare_atlas = purchase_book("Atlas of Ancient Oceans", "ISBN-978-0-01");
    println!("1️⃣ Purchased by Downtown Branch:\n   '{rare_atlas}'\n");

    // ------------------------------------------------------------------------
    // 2. TRANSFERRING PERMANENTLY TO ANOTHER BRANCH (`Move`)
    // ------------------------------------------------------------------------
    // Downtown permanently donates `rare_atlas` to Harbor Branch.
    // Ownership MOVES into `transfer_to_branch` and out to `harbor_branch_book`.
    // Uncommenting `println!("{rare_atlas}");` below would fail to compile —
    // preventing Downtown from accidentally lending out a book it already shipped away!
    let mut harbor_branch_book = transfer_to_branch(rare_atlas, "Harbor Branch");
    println!("2️⃣ Permanently Moved to Harbor Branch:\n   '{harbor_branch_book}'\n");

    // ------------------------------------------------------------------------
    // 3. ORDERING A DUPLICATE COPY FOR DOWNTOWN (`.clone()`)
    // ------------------------------------------------------------------------
    // If Downtown also wants its own copy, it explicitly orders a fresh physical duplicate!
    let downtown_duplicate = harbor_branch_book.clone();
    println!("3️⃣ Cloned a Second Physical Copy:\n   '{downtown_duplicate}'\n");

    // ------------------------------------------------------------------------
    // 4. THREE PATRONS READING SIMULTANEOUSLY (Shared Borrow `&`)
    // ------------------------------------------------------------------------
    // Three patrons sit around the reading-room table looking at `harbor_branch_book`
    // at the exact same time. Nobody is tearing or writing on pages, so unlimited
    // shared references (`&`) are 100% safe!
    println!("4️⃣ Reading Room (3 Simultaneous Shared Readers `&`):");
    let patron_1_view = &harbor_branch_book;
    let patron_2_view = &harbor_branch_book;
    let patron_3_view = &harbor_branch_book;

    println!(
        "   👀 Patron Maya reads : {}",
        read_title_only(patron_1_view)
    );
    println!(
        "   👀 Patron Leo reads  : {}",
        read_title_only(patron_2_view)
    );
    println!(
        "   👀 Patron Sam reads  : {}",
        read_title_only(patron_3_view)
    );
    println!();
    // ✨ Non-Lexical Lifetimes: All 3 patrons finish reading on the line above!
    //    Now the book is completely free to go to the restoration desk.

    // ------------------------------------------------------------------------
    // 5. RESTORATION DESK REPAIR STAMP (Exclusive Mutable Borrow `&mut`)
    // ------------------------------------------------------------------------
    // While the bookbinder holds `&mut harbor_branch_book` to glue the spine and
    // stamp a repair note, NO patron may read it simultaneously.
    restore_and_stamp_book(&mut harbor_branch_book, "Spine reinforced 2026");
    println!("5️⃣ Returned from Restoration Desk (`&mut` Exclusive Edit):");
    println!("   🛠️ '{harbor_branch_book}'\n");

    // ------------------------------------------------------------------------
    // 6. ZERO-COPY CATALOG PREVIEW SLICES (`&str` & `&[String]`)
    // ------------------------------------------------------------------------
    // Display the featured middle shelf (`&[String]`) and short title previews (`&str`)
    // without allocating a single extra String on the Heap!
    let full_shelf = [
        purchase_book("Rust for Absolute Beginners", "ISBN-101"),
        harbor_branch_book,
        downtown_duplicate,
        purchase_book("Systems Design Illustrated", "ISBN-404"),
    ];

    println!("6️⃣ Featured Middle-Shelf Slice (`&full_shelf[1..3]` — Zero Copies!):");
    let featured_window: &[String] = &full_shelf[1..3];
    for (idx, book_entry) in featured_window.iter().enumerate() {
        let preview = catalog_teaser_slice(book_entry, 23);
        println!("   📖 Featured #{}: '{preview}...'", idx + 1);
    }
}

/// Allocates a new book record on the Heap and gives ownership to the caller.
pub fn purchase_book(title: &str, isbn: &str) -> String {
    format!("{title} [{isbn}]")
}

/// Takes ownership of `book` (`Move`), tags the receiving branch, and returns ownership.
pub fn transfer_to_branch(mut book: String, new_branch: &str) -> String {
    book.push_str(" | Held at: ");
    book.push_str(new_branch);
    book
}

/// Borrows a book record immutably (`&str`) and returns a zero-copy slice of just the title.
pub fn read_title_only(book_record: &str) -> &str {
    match book_record.find(" [") {
        Some(bracket_pos) => &book_record[..bracket_pos],
        None => book_record,
    }
}

/// Exclusively borrows a book (`&mut String`) to append a restoration stamp in-place.
pub fn restore_and_stamp_book(book_record: &mut String, note: &str) {
    book_record.push_str(" | 🛠️ Restored: ");
    book_record.push_str(note);
}

/// Safely slices up to `max_chars` Unicode characters as a `&str` without panicking on UTF-8!
pub fn catalog_teaser_slice(text: &str, max_chars: usize) -> &str {
    match text.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &text[..byte_idx],
        None => text,
    }
}

// ============================================================================
// 🧪 Unit Tests
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_purchase_and_branch_transfer_moves_cleanly() {
        let b = purchase_book("Oceanography", "ISBN-01");
        let moved = transfer_to_branch(b, "North Branch");
        assert_eq!(moved, "Oceanography [ISBN-01] | Held at: North Branch");
    }

    #[test]
    fn test_simultaneous_readers_and_title_slice() {
        let book = purchase_book("The Borrow Checker Guide", "ISBN-99");
        let r1 = read_title_only(&book);
        let r2 = read_title_only(&book);
        assert_eq!(r1, "The Borrow Checker Guide");
        assert_eq!(r1, r2);
    }

    #[test]
    fn test_restoration_mutable_borrow() {
        let mut book = purchase_book("Old Manuscript", "ISBN-07");
        restore_and_stamp_book(&mut book, "New cover");
        assert!(book.ends_with("| 🛠️ Restored: New cover"));
    }

    #[test]
    fn test_catalog_teaser_slice_respects_utf8_boundaries() {
        let emoji_title = "🦀 Rust Classics [ISBN-55]";
        // Even though '🦀' takes 4 bytes, `catalog_teaser_slice` slices cleanly by character count!
        assert_eq!(catalog_teaser_slice(emoji_title, 6), "🦀 Rust");
        assert_eq!(catalog_teaser_slice("Short", 20), "Short");
    }
}
