// ============================================================================
// 📦 Module 01: Variables, Mutability & Data Types — Interactive Walkthrough
// Run from repo root : cargo run -p variables-and-data-types
// Run unit tests     : cargo test -p variables-and-data-types
// ============================================================================

// 🏛️ CONSTANTS (`const`)
// Engraved in stone before your program even starts!
// Rules for `const`:
//   1. Always written in SCREAMING_SNAKE_CASE.
//   2. Always requires an explicit data type (`: u32`).
//   3. Cannot use `mut` — it can NEVER change while the program runs.
const MINUTES_PER_HOUR: u32 = 60;

/// Helper function used in both `main` and our unit tests below.
/// Converts Celsius to Fahrenheit using explicit `f64` decimal math.
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

fn main() {
    println!("============================================================");
    println!("📦 MODULE 01: VARIABLES, MUTABILITY & DATA TYPES WALKTHROUGH");
    println!("============================================================\n");

    // ------------------------------------------------------------------------
    // 1️⃣ IMMUTABLE (`let`) vs. MUTABLE (`let mut`) vs. CONSTANT (`const`)
    // ------------------------------------------------------------------------
    println!("--- 1. Storage Boxes: Sealed (`let`) vs. Unlocked (`let mut`) ---");

    // `let` puts a value in a box and seals it with tape.
    // Rust automatically infers `birth_year` is an `i32` (32-bit signed integer).
    let birth_year = 2001;

    // `let mut` puts a whiteboard label on the box so we can update its contents!
    let mut player_score = 0;
    println!("Initial state -> Birth Year: {birth_year}, Score: {player_score}");

    player_score += 25; // ✅ Allowed because we asked for `mut`!
    player_score += 50;
    println!("Updated score -> Score is now: {player_score}");
    println!("Constant rule -> Every hour always has {MINUTES_PER_HOUR} minutes.\n");

    // ------------------------------------------------------------------------
    // 2️⃣ SHADOWING: Replacing an Old Box with a Brand-New Box
    // ------------------------------------------------------------------------
    println!("--- 2. Shadowing: Reusing a Good Name Safely ---");

    // Imagine receiving messy text from a form: "   42   "
    // Instead of inventing ugly names like `input_str`, `trimmed_str`, `parsed_num`,
    // Shadowing (`let` again) retires the old box and creates a fresh, sealed box!
    let user_age_input = "   29   ";
    println!("Step A (raw text)     : '{user_age_input}'");

    let user_age_input = user_age_input.trim(); // Still text (`&str`), spaces removed
    println!("Step B (trimmed text) : '{user_age_input}'");

    let user_age_input: u32 = user_age_input
        .parse()
        .expect("Should be a valid whole number"); // Now a number (`u32`) — and sealed!
    println!(
        "Step C (number + 1)   : Next year you will be {}\n",
        user_age_input + 1
    );

    // ------------------------------------------------------------------------
    // 3️⃣ INTEGERS, UNDERSCORES & OVERFLOW PROTECTION
    // ------------------------------------------------------------------------
    println!("--- 3. Whole Numbers (Integers) & Safe Overflow Math ---");

    // Underscores `_` are purely for human eyes (like commas in 8,100,000,000).
    // Rust completely ignores them: `1_000` is identical to `1000`.
    let world_population: u64 = 8_100_000_000;
    let freezer_temp_c: i8 = -18; // `i8` holds -128 to 127 (signed = allows minus sign)
    let battery_percent: u8 = 15; // `u8` holds 0 to 255 (unsigned = zero or positive only)

    // What happens if a `u8` (minimum 0) loses 50% battery when it only has 15%?
    // Normal `15 - 50` would crash (panic) in debug mode because `u8` cannot be negative!
    // `.saturating_sub(50)` safely clamps the result at the floor (`0`).
    let drained_battery = battery_percent.saturating_sub(50);

    println!("World population : {world_population}");
    println!("Freezer temp     : {freezer_temp_c}°C");
    println!("Battery drain    : {battery_percent}% - 50% (saturating) = {drained_battery}%\n");

    // ------------------------------------------------------------------------
    // 4️⃣ FLOATS (`f64`) & EXPLICIT `as` CASTING
    // ------------------------------------------------------------------------
    println!("--- 4. Decimals (Floats) & Explicit Type Conversion (`as`) ---");

    // Rust NEVER secretly mixes whole numbers (`i32`) and decimals (`f64`).
    // You must convert explicitly with `as` so rounding surprises can't hide!
    let completed_quests: i32 = 7;
    let total_quests: i32 = 8;

    let completion_ratio: f64 = (completed_quests as f64) / (total_quests as f64);
    let room_temp_c: f64 = 22.5;
    let room_temp_f: f64 = celsius_to_fahrenheit(room_temp_c);

    println!(
        "Quest progress   : {completed_quests}/{total_quests} = {:.1}%",
        completion_ratio * 100.0
    );
    println!("Room temperature : {room_temp_c:.1}°C is {room_temp_f:.1}°F\n");

    // ------------------------------------------------------------------------
    // 5️⃣ BOOLEANS (`bool`) & UNICODE CHARACTERS (`char`)
    // ------------------------------------------------------------------------
    println!("--- 5. Booleans (`bool`) & 4-Byte Unicode Characters (`char`) ---");

    let is_door_locked: bool = false;
    let can_enter_dungeon: bool = !is_door_locked; // `!` flips false -> true

    // Single quotes `' '` create a single `char` (any letter, symbol, or emoji!).
    // Double quotes `" "` create a text string slice (`&str`).
    let grade_letter: char = 'A';
    let japanese_kanji: char = '錆'; // Means "rust" in Japanese!
    let mascot_emoji: char = '🦀';

    println!("Door locked? {is_door_locked} -> Can enter? {can_enter_dungeon}");
    println!("Chars showcase   : '{grade_letter}', '{japanese_kanji}', '{mascot_emoji}'\n");

    // ------------------------------------------------------------------------
    // 6️⃣ COMPOUND TYPES: TUPLES & FIXED-SIZE ARRAYS
    // ------------------------------------------------------------------------
    println!("--- 6. Compound Types: Tuples vs. Arrays ---");

    // A Tuple groups a fixed number of DIFFERENT types together:
    let astronaut_profile: (&str, u16, f64, bool) = ("Maya", 34, 168.5, true);

    // Way 1: Destructuring (unpacking all items into named variables at once)
    let (name, age, height_cm, is_active) = astronaut_profile;
    println!(
        "Tuple unpacked   -> Astronaut {name}, age {age}, {height_cm} cm, active: {is_active}"
    );

    // Way 2: Dot-index access (`.0` is the FIRST item!)
    println!(
        "Tuple dot access -> First item (.0) is '{}'",
        astronaut_profile.0
    );

    // An Array groups a fixed number of the EXACT SAME type (`[Type; Length]`):
    let weekday_temps_c: [i32; 5] = [19, 21, 22, 20, 18];
    let bonus_lives: [u8; 3] = [1; 3]; // Shorthand! Creates `[1, 1, 1]`

    // Computers count starting from ZERO: index 0 is the 1st item, index 4 is the 5th!
    println!(
        "Array indexing   -> Monday (index 0): {}°C, Friday (index 4): {}°C",
        weekday_temps_c[0], weekday_temps_c[4]
    );
    println!("Repeat shorthand -> Bonus lives array: {bonus_lives:?}");

    println!("\n🎉 Walkthrough complete! Try the real-world examples next:");
    println!("   cargo run -p variables-and-data-types --example coffee_shop_bill");
    println!("   cargo run -p variables-and-data-types --example character_stats_sheet");
}

// ============================================================================
// 🧪 UNIT TESTS (`cargo test -p variables-and-data-types`)
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_to_fahrenheit_converts_accurately() {
        let freezing_f = celsius_to_fahrenheit(0.0);
        let room_f = celsius_to_fahrenheit(25.0);
        assert!((freezing_f - 32.0).abs() < 1e-9);
        assert!((room_f - 77.0).abs() < 1e-9);
    }

    #[test]
    fn saturating_sub_prevents_underflow() {
        let hp: u8 = 10;
        let hp_after_big_hit = hp.saturating_sub(45);
        assert_eq!(hp_after_big_hit, 0);
    }

    #[test]
    fn shadowing_can_change_types_cleanly() {
        let raw_spaces = "    ";
        let raw_spaces = raw_spaces.len();
        assert_eq!(raw_spaces, 4);
    }

    #[test]
    fn tuple_and_array_indexing_start_at_zero() {
        let coords: (i32, i32) = (12, -7);
        let inventory: [&str; 3] = ["Map", "Compass", "Lantern"];

        assert_eq!(coords.0, 12);
        assert_eq!(coords.1, -7);
        assert_eq!(inventory[0], "Map");
        assert_eq!(inventory[2], "Lantern");
    }
}
