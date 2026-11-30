// ============================================================================
// 👋 Module 00: Getting Started with Programming & Rust
// ============================================================================
// Welcome! If you have NEVER written a single line of code before, take a deep
// breath — you are in the exact right place.
//
// How to run this file from the workspace root:
//     cargo run -p getting-started
//
// Or from inside the `00-getting-started` folder:
//     cargo run
// ============================================================================

// ----------------------------------------------------------------------------
// 💬 WHAT ARE COMMENTS?
// ----------------------------------------------------------------------------
// Any line starting with two forward slashes `//` is a SINGLE-LINE COMMENT.
// The Rust compiler (`rustc`) completely ignores comments! They exist purely
// as helpful sticky notes for human readers (including future you!).

/*
   You can also write a MULTI-LINE BLOCK COMMENT using `/*` to open
   and `*/` to close. Everything inside here is ignored by the computer,
   no matter how many lines it spans!
*/

// ----------------------------------------------------------------------------
// 🚪 THE FRONT DOOR: `fn main()`
// ----------------------------------------------------------------------------
// - `fn` stands for "function" (a named recipe of instructions).
// - `main` is the special front door of every Rust program. When you run your
//   program, the computer ALWAYS starts right here at the opening `{` brace
//   and executes your instructions from TOP to BOTTOM, one statement at a time,
//   until it reaches the closing `}` brace at the bottom.
fn main() {
    // ========================================================================
    // 1️⃣ SEQUENTIAL EXECUTION & `println!`
    // ========================================================================
    // Notice the exclamation mark `!` in `println!` — that means it is a Rust
    // MACRO (a supercharged built-in tool that formats and prints text).
    // Every complete instruction ends with a semicolon `;` — just like a
    // period `.` at the end of an English sentence!
    println!("============================================================");
    println!("🦀 Welcome to Rust — Your First Native Computer Program! 🦀");
    println!("============================================================\n");

    println!("[1] Sequential Execution (Top -> Bottom):");
    println!("    First, the computer runs line A.");
    println!("    Second, it moves down to line B.");
    println!("    Third, it finishes line C — never out of order!\n");

    // ========================================================================
    // 2️⃣ `print!` vs `println!` (STAYING ON THE SAME LINE)
    // ========================================================================
    // - `print!`   writes text WITHOUT pressing "Enter" at the end.
    // - `println!` writes text AND presses "Enter" (adds a new line) at the end.
    println!("[2] `print!` vs `println!`:");
    print!("    Loading Rust superpowers... ");
    print!("50%... ");
    println!("100% Done! ⚡\n");

    // ========================================================================
    // 3️⃣ PLACEHOLDERS `{}` (STRING INTERPOLATION)
    // ========================================================================
    // Curly braces `{}` inside quotes act like fill-in-the-blank slots.
    // Rust replaces `{}` with whatever value or variable you give it!
    println!("[3] Fill-in-the-Blank Placeholders `{{}}`:");

    let mascot = "Ferris the Crab";
    let release_year = 2015;

    // You can put variable names directly inside `{}`:
    println!("    Meet {mascot}! Rust 1.0 launched in {release_year}.");

    // Or pass expressions (like math!) after a comma `,`:
    println!("    Quick math: 6 * 7 = {}", 6 * 7);
    println!("    Seconds in an hour: 60 * 60 = {}\n", 60 * 60);

    // ========================================================================
    // 4️⃣ NUMBER ALIGNMENT & DECIMAL FORMATTING (`{:.2}`, `{:>8}`)
    // ========================================================================
    // Adding a colon `:` inside `{}` lets you style how values look:
    // - `{:.2}`  -> Show a decimal number rounded to 2 decimal places
    // - `{:>8}`  -> Right-align inside an 8-character-wide column
    // - `{:<12}` -> Left-align inside a 12-character-wide column
    // - `{:0>4}` -> Pad with leading zeros to 4 characters wide
    println!("[4] Number Formatting & Column Alignment:");

    let coffee_price = 4.5;
    let muffin_price = 3.259;
    let ticket_number = 7;

    println!("    {:<12} | {:>8}", "Item", "Price");
    println!("    {:<12} | ${:>7.2}", "Latte", coffee_price);
    println!("    {:<12} | ${:>7.2}", "Muffin", muffin_price);
    println!("    Ticket ID    | #{ticket_number:0>4}\n");

    // ========================================================================
    // 5️⃣ DEBUG `{:?}` vs PRETTY-DEBUG `{:#?}`
    // ========================================================================
    // Plain `{}` is for clean, end-user display ("Display" mode).
    // Some data shapes — like lists `[1, 2, 3]` or grouped tuples — don't have
    // a single "obvious" way to look for end users, so developers inspect them
    // using Debug mode `{:?}` (compact) or Pretty-Debug mode `{:#?}` (multi-line).
    println!("[5] Developer Inspection (`{{:?}}` vs `{{:#?}}`):");

    let rgb_rust_orange = (247, 76, 0);
    let prime_numbers = [2, 3, 5, 7, 11];

    println!("    Compact Debug `{{:?}}`:  {rgb_rust_orange:?}");
    println!("    Array Debug   `{{:?}}`:  {prime_numbers:?}");
    println!("    Pretty Debug  `{{:#?}}`:\n{prime_numbers:#?}\n");

    // ========================================================================
    // 6️⃣ ESCAPE CHARACTERS (`\n`, `\t`, `\"`, `\\`)
    // ========================================================================
    // A backslash `\` inside quotes tells Rust the next character is special:
    // - `\n` -> Newline (press Enter)
    // - `\t` -> Tab (indent horizontally)
    // - `\"` -> Print a literal double-quote mark without ending the string
    // - `\\` -> Print a single literal backslash
    println!("[6] Escape Characters (`\\n`, `\\t`, `\\\"`, `\\\\`):");
    println!("    Line 1\n    Line 2 (created with \\n)");
    println!("    Column A\tColumn B\tColumn C (spaced with \\t)");
    println!("    Ferris says: \"You are officially a Rustacean!\"");
    println!("    Windows folder style: C:\\Projects\\Rust\n");

    println!("✅ Tour complete! Next, try running the practical examples:");
    println!("   cargo run -p getting-started --example business_card");
    println!("   cargo run -p getting-started --example execution_steps");
}

// ----------------------------------------------------------------------------
// 🧪 AUTOMATED UNIT TESTS (`cargo test -p getting-started`)
// ----------------------------------------------------------------------------
// Rust has testing built right into the language! `format!` works identically
// to `println!`, except instead of printing to the screen, it returns a piece
// of text so we can double-check our formatting rules automatically.
#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_math_and_variables_work() {
        let language = "Rust";
        let message = format!("{language} makes 6 * 7 = {}", 6 * 7);
        assert_eq!(message, "Rust makes 6 * 7 = 42");
    }

    #[test]
    fn decimal_and_padding_formats_work() {
        let price = 4.5_f64;
        assert_eq!(format!("${price:.2}"), "$4.50");
        assert_eq!(format!("{:>6}", 42), "    42");
        assert_eq!(format!("{:<6}", "Hi"), "Hi    ");
        assert_eq!(format!("{:0>4}", 7), "0007");
    }

    #[test]
    fn debug_formatting_inspects_collections() {
        let coords = (10, 20);
        assert_eq!(format!("{coords:?}"), "(10, 20)");
    }
}
