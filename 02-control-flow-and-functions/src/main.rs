// ============================================================================
// Module 02: Control Flow & Functions — Interactive Guided Tour
// Run this file from the workspace root:
//     cargo run -p control-flow-and-functions
// Run the automated unit tests at the bottom of this file:
//     cargo test -p control-flow-and-functions
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  🧭 Module 02: Control Flow & Functions (Guided Tour)");
    println!("============================================================\n");

    // ------------------------------------------------------------------------
    // 1. FUNCTIONS, STATEMENTS vs. EXPRESSIONS, AND `()` (UNIT TYPE)
    // ------------------------------------------------------------------------
    // `print_section` performs an action (printing) and returns `()` (nothing).
    print_section("1. Functions & Block Expressions");

    let dinner_bill = 48.00;
    let tip = calculate_tip(dinner_bill, 15.0);
    println!("Dinner bill: ${dinner_bill:.2} | 15% tip: ${tip:.2}");

    // Even a `{ ... }` block is an expression! Statements inside end with `;`,
    // and the final line WITHOUT `;` hands its value out to `final_tab`.
    let final_tab = {
        let tax = dinner_bill * 0.08; // Statement (ends with `;`)
        dinner_bill + tax + tip // Tail expression (NO `;` -> returned!)
    };
    println!("Total tab (with 8% tax + tip): ${final_tab:.2}\n");

    // ------------------------------------------------------------------------
    // 2. EARLY `return` GUARD CLAUSES vs. TAIL EXPRESSIONS
    // ------------------------------------------------------------------------
    print_section("2. Early `return` vs. Tail Expressions");

    println!(
        "Valid 20% coupon on $50.00   -> ${:.2}",
        apply_discount(50.0, 20.0)
    );
    println!(
        "Invalid 150% coupon (guarded) -> ${:.2}\n",
        apply_discount(50.0, 150.0)
    );

    // ------------------------------------------------------------------------
    // 3. `if / else` EXPRESSIONS & BOOLEAN LOGIC (`&&`, `||`, `!`)
    // ------------------------------------------------------------------------
    print_section("3. `if / else` Expressions & Boolean Logic");

    let battery_percent = 18;
    // Notice `let power_mode = if ...` — no cryptic `? :` ternary needed!
    // Both branches return `&str` (text), and `;` closes the `let` statement.
    let power_mode = if battery_percent < 20 {
        "🔋 Low-Power Saver"
    } else if battery_percent < 80 {
        "⚖️ Balanced Mode"
    } else {
        "🚀 High Performance"
    };
    println!("Battery at {battery_percent}% -> {power_mode}");

    // Rust never guesses "truthiness" (`if 1` won't compile).
    // Combine explicit `bool` checks with `&&` (AND), `||` (OR), and `!` (NOT):
    let rider_height_cm = 135;
    let has_adult_chaperone = true;
    let ride_closed_for_rain = false;

    let allowed = can_ride_coaster(rider_height_cm, has_adult_chaperone, ride_closed_for_rain);
    println!(
        "Coaster check ({rider_height_cm}cm, adult={has_adult_chaperone}, rain={ride_closed_for_rain}) -> Allowed? {allowed}\n"
    );

    // ------------------------------------------------------------------------
    // 4. `loop` RETURNING A VALUE (`break value;`) + `continue`
    // ------------------------------------------------------------------------
    print_section("4. `loop` Returning a Value & `continue`");

    let mut candidate = 1;
    let first_power_over_500 = loop {
        candidate *= 2;
        if candidate > 500 {
            // `break` can carry an answer right out of `loop`!
            break candidate;
        }
    };
    println!("First power of 2 strictly above 500: {first_power_over_500}");

    // `continue` skips the rest of the current lap and jumps to the next lap.
    let mut odd_sum = 0;
    for num in 1..=10 {
        if num % 2 == 0 {
            continue; // Skip even numbers!
        }
        odd_sum += num;
    }
    println!("Sum of odd numbers in 1..=10 (skipping evens with `continue`): {odd_sum}\n");

    // ------------------------------------------------------------------------
    // 5. NESTED LOOPS & LOOP LABELS (`'search:`)
    // ------------------------------------------------------------------------
    print_section("5. Nested Loops with a `'search:` Loop Label");

    // Imagine a 3-row by 4-column cinema seating chart where `0` = free seat
    // and `1` = taken seat. Let's find the very first free seat!
    let cinema_seats = [
        [1, 1, 1, 1], // Row 1 (full)
        [1, 1, 0, 1], // Row 2 (seat 3 is open!)
        [0, 0, 0, 0], // Row 3 (open, but we stop as soon as we find Row 2 Seat 3)
    ];

    if let Some((row, seat)) = find_first_open_seat(&cinema_seats) {
        println!("Found first available cinema seat at Row {row}, Seat {seat}!\n");
    }

    // ------------------------------------------------------------------------
    // 6. `while` LOOPS (CONDITION-DRIVEN REPETITION)
    // ------------------------------------------------------------------------
    print_section("6. `while` Loop Rocket Countdown");

    let mut countdown = 4;
    print!("Launch sequence: ");
    while countdown > 0 {
        print!("{countdown}... ");
        countdown -= 1;
    }
    println!("Liftoff! 🚀\n");

    // ------------------------------------------------------------------------
    // 7. `for` LOOPS OVER RANGES (`0..3`, `1..=6`, `.rev()`) & ARRAYS
    // ------------------------------------------------------------------------
    print_section("7. `for` Loops Over Ranges & Arrays");

    print!("Exclusive `0..4`  -> ");
    for i in 0..4 {
        print!("{i} ");
    }
    println!("(stops BEFORE 4)");

    print!("Inclusive `1..=4` -> ");
    for i in 1..=4 {
        print!("{i} ");
    }
    println!("(INCLUDES 4!)");

    print!("Reversed `(1..=4).rev()` -> ");
    for i in (1..=4).rev() {
        print!("{i} ");
    }
    println!();

    let daily_steps = [6_400, 8_120, 10_350];
    println!("\nWalking tracker array:");
    for steps in daily_steps {
        let badge = if steps >= 10_000 {
            "🏅 Goal Met!"
        } else {
            "👟 Keep Going"
        };
        println!("  • {steps:>6} steps -> {badge}");
    }

    println!("\nClassic FizzBuzz mini check (1..=15):");
    print!("  ");
    for n in 1..=15 {
        print!("{} ", fizz_buzz_label(n));
    }
    println!("\n\n✅ Tour complete! Try `--example atm_machine_simulator` next.");
}

// ============================================================================
// HELPER FUNCTIONS (Demonstrating Signatures, `()`, `return`, & Expressions)
// ============================================================================

/// Prints a formatted section header.
/// Because there is no `-> Type` in the signature, this function returns `()`
/// (the empty "unit" type — it performs an action without handing back data).
fn print_section(title: &str) {
    println!("--- {title} ---");
}

/// Calculates a tip from `bill` and `percent`.
/// Notice the last line has NO semicolon — that expression IS the return value!
fn calculate_tip(bill: f64, percent: f64) -> f64 {
    bill * (percent / 100.0)
}

/// Applies a percentage discount to `price`.
/// Uses `return` early as a "bouncer at the door" (guard clause) if inputs are
/// invalid, then uses a clean tail expression at the bottom for normal cases.
fn apply_discount(price: f64, discount_percent: f64) -> f64 {
    if price <= 0.0 {
        return 0.0; // 🚪 Early return: negative or zero price makes no sense
    }
    if !(0.0..=100.0).contains(&discount_percent) {
        return price; // 🚪 Early return: ignore impossible coupons (<0% or >100%)
    }

    price * (1.0 - discount_percent / 100.0) // ✅ Normal tail expression
}

/// Combines `&&` (AND), `||` (OR), and `!` (NOT) into a single boolean expression.
/// Rule: Ride must NOT be closed for rain, AND rider must be >= 140cm tall
/// (or >= 120cm tall WITH an adult chaperone).
fn can_ride_coaster(height_cm: u32, with_adult: bool, closed_for_rain: bool) -> bool {
    !closed_for_rain && (height_cm >= 140 || (height_cm >= 120 && with_adult))
}

/// Scans a 2D seating grid (`0` = open, `1` = taken) and uses a `'search:` loop
/// label to break out of BOTH loops the instant the first open seat is found.
fn find_first_open_seat(grid: &[[u8; 4]; 3]) -> Option<(usize, usize)> {
    let mut result = None;

    'search: for (row_index, row) in grid.iter().enumerate() {
        for (seat_index, &status) in row.iter().enumerate() {
            if status == 0 {
                // Convert 0-based computer indices into human 1-based numbers
                result = Some((row_index + 1, seat_index + 1));
                break 'search; // 🚀 Exits BOTH the inner and outer loops at once!
            }
        }
    }

    result
}

/// Classic interview helper demonstrating clean `if / else if / else` chains.
#[allow(clippy::manual_is_multiple_of)] // Keep `%` clear for beginners & all Rust versions
fn fizz_buzz_label(n: u32) -> &'static str {
    if n % 15 == 0 {
        "FizzBuzz"
    } else if n % 3 == 0 {
        "Fizz"
    } else if n % 5 == 0 {
        "Buzz"
    } else {
        "·"
    }
}

// ============================================================================
// AUTOMATED UNIT TESTS (`cargo test -p control-flow-and-functions`)
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_tip() {
        assert!((calculate_tip(40.0, 15.0) - 6.0).abs() < 1e-9);
        assert!((calculate_tip(100.0, 0.0) - 0.0).abs() < 1e-9);
    }

    #[test]
    fn test_apply_discount_guards_and_math() {
        assert!((apply_discount(50.0, 20.0) - 40.0).abs() < 1e-9);
        // Guard clauses: invalid negative price -> 0.0; impossible 150% -> unchanged price
        assert_eq!(apply_discount(-10.0, 20.0), 0.0);
        assert_eq!(apply_discount(50.0, 150.0), 50.0);
    }

    #[test]
    fn test_can_ride_coaster_boolean_logic() {
        assert!(can_ride_coaster(145, false, false)); // Tall enough solo
        assert!(can_ride_coaster(130, true, false)); // Chaperone unlocks 120..139cm
        assert!(!can_ride_coaster(130, false, false)); // Needs chaperone
        assert!(!can_ride_coaster(160, true, true)); // Closed for rain blocks everyone!
    }

    #[test]
    fn test_find_first_open_seat_label_break() {
        let chart = [[1, 1, 1, 1], [1, 0, 0, 1], [0, 0, 0, 0]];
        assert_eq!(find_first_open_seat(&chart), Some((2, 2)));

        let sold_out = [[1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 1]];
        assert_eq!(find_first_open_seat(&sold_out), None);
    }

    #[test]
    fn test_fizz_buzz_label() {
        assert_eq!(fizz_buzz_label(3), "Fizz");
        assert_eq!(fizz_buzz_label(5), "Buzz");
        assert_eq!(fizz_buzz_label(15), "FizzBuzz");
        assert_eq!(fizz_buzz_label(7), "·");
    }
}
