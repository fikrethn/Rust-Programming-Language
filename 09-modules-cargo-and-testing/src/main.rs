// ============================================================================
// Binary Entrypoint (`src/main.rs`) for Module 09
// Imports public modules from our sibling library crate (`src/lib.rs`)!
// ============================================================================

use modules_cargo_and_testing::stats::{clamp, mean};
use modules_cargo_and_testing::text_utils::slugify;

fn main() {
    println!("=== 🏗️ Module 09: Modules, Crates & Testing ===\n");

    let accuracies = [0.91, 0.94, 0.97, 0.94];
    if let Some(avg) = mean(&accuracies) {
        println!("stats::mean({accuracies:?}) = {avg:.3}");
    }

    let raw_probability = 1.15;
    println!(
        "stats::clamp({raw_probability}, 0.0, 1.0) = {:.2}",
        clamp(raw_probability, 0.0, 1.0)
    );

    let article = "Rust 101: Zero to AI Engineering!";
    println!("text_utils::slugify({article:?}) -> '{}'", slugify(article));

    println!("\n💡 Tip: Run `cargo test -p modules-cargo-and-testing` to run unit + doc tests!");
}
