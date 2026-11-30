// ============================================================================
// Module 00: Getting Started with Programming & Rust
// Run this file with: cargo run -p getting-started
// ============================================================================

// `fn main()` is the entry point of every Rust executable program.
// Execution starts at the top curly brace `{` and runs line by line.
fn main() {
    // 1. Basic screen output with the `println!` macro
    println!("==============================================");
    println!("🦀 Welcome to Rust Programming — Module 00! 🦀");
    println!("==============================================\n");

    // 2. Printing text without a newline (`print!`) vs with a newline (`println!`)
    print!("Compiling thoughts... ");
    println!("Done! Ready to learn.");

    // 3. String interpolation: insert values cleanly using `{}`
    let mascot = "Ferris the Crab";
    let age_in_years = 11;
    println!("Meet {mascot}! Rust 1.0 has been rock-solid for {age_in_years}+ years.");

    // 4. Doing quick math right inside placeholders
    println!("2 + 2 = {}", 2 + 2);
    println!("Seconds in a day = {}", 60 * 60 * 24);

    // 5. Debug formatting `{:?}` prints programmer-friendly representations
    println!("RGB Orange Color Tuple: {:?}", (247, 76, 0));

    println!("\n✅ Congratulations! You just ran your first native Rust binary.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn sanity_math_works() {
        assert_eq!(2 + 2, 4);
    }
}
