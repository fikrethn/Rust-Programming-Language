// ============================================================================
// 🪜 Practical Example 2: Execution Order, Helper Functions & Progress Logs
// ============================================================================
// Run this example from anywhere in the workspace with:
//     cargo run -p getting-started --example execution_steps
//
// What this visual walkthrough demonstrates:
//   1. Top-to-bottom execution flow inside `fn main()`
//   2. A sneak peek at helper functions (`fn`) — how `main()` temporarily jumps
//      to a helper recipe and returns right back where it left off!
//   3. Standard Output (`println!`) vs Standard Error (`eprintln!`)
//   4. Building a clean ASCII progress bar in the terminal
// ============================================================================

/// Builds an ASCII progress bar like `[##########----------]  50%`
fn build_progress_bar(percent: usize) -> String {
    let clamped = percent.min(100);
    let total_slots = 20;
    let filled_slots = (clamped * total_slots) / 100;
    let empty_slots = total_slots - filled_slots;

    let filled = "#".repeat(filled_slots);
    let empty = "-".repeat(empty_slots);
    format!("[{filled}{empty}] {clamped:>3}%")
}

/// Prints a numbered execution step and an ASCII progress bar to Standard Output.
fn announce_step(step_number: u8, percent: usize, description: &str) {
    let bar = build_progress_bar(percent);
    println!("  Step {step_number}: {bar}  ->  {description}");
}

// Notice that `build_progress_bar` and `announce_step` are written ABOVE `main`,
// yet Rust does NOT run them first! Execution ALWAYS begins at `fn main()`.
fn main() {
    println!("\n================================================================");
    println!("🚀 VISUALIZING HOW RUST EXECUTES YOUR PROGRAM STEP BY STEP");
    println!("================================================================\n");

    // ------------------------------------------------------------------------
    // 1. ENTERING `main()`
    // ------------------------------------------------------------------------
    println!("▶ [ENTER main()] The operating system just opened the front door.\n");

    // ------------------------------------------------------------------------
    // 2. CALLING A HELPER FUNCTION REPEATEDLY (TOP TO BOTTOM)
    // ------------------------------------------------------------------------
    // Each time `announce_step(...)` is called:
    //   1. Rust pauses `main()` at that exact line
    //   2. Jumps up to `announce_step(...)` (which calls `build_progress_bar(...)`)
    //   3. Prints the formatted progress bar
    //   4. Returns right back to `main()` to run the very next line!
    announce_step(1, 0, "Reading Cargo.toml project manifest");
    announce_step(2, 25, "Checking syntax & types with rustc");
    announce_step(3, 50, "Translating source code into machine instructions");

    // ------------------------------------------------------------------------
    // 3. STANDARD OUTPUT (`println!`) vs STANDARD ERROR (`eprintln!`)
    // ------------------------------------------------------------------------
    // Every terminal program actually has TWO output pipes:
    //   - `stdout` (`println!`)  -> Normal program results & user output
    //   - `stderr` (`eprintln!`) -> Diagnostics, warnings, and status alerts
    // Why two? Because if someone saves your program's output to a file
    // (`cargo run > report.txt`), `println!` goes into `report.txt` while
    // `eprintln!` still shows up live on their screen!
    println!();
    eprintln!("  ⚠️  [DIAGNOSTIC via eprintln!] Cache folder was cold; rebuilding fresh binary.");
    println!();

    announce_step(4, 75, "Linking native binary executable");
    announce_step(5, 100, "Launch complete — running at full hardware speed!");

    // ------------------------------------------------------------------------
    // 4. EXITING `main()`
    // ------------------------------------------------------------------------
    println!(
        "\n⏹ [EXIT main()] Reached closing `}}` brace. Program finished cleanly (exit code 0)!\n"
    );
}

#[cfg(test)]
mod tests {
    use super::build_progress_bar;

    #[test]
    fn progress_bar_renders_accurate_boundaries() {
        assert_eq!(build_progress_bar(0), "[--------------------]   0%");
        assert_eq!(build_progress_bar(50), "[##########----------]  50%");
        assert_eq!(build_progress_bar(100), "[####################] 100%");
        // Values over 100 safely clamp to 100%
        assert_eq!(build_progress_bar(150), "[####################] 100%");
    }
}
