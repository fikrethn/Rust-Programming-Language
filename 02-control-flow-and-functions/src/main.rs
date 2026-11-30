// ============================================================================
// Module 02: Functions & Control Flow
// Run this file with: cargo run -p control-flow-and-functions
// ============================================================================

fn main() {
    println!("=== 🧭 Module 02: Functions & Control Flow ===\n");

    // 1. Calling functions with parameters and return values
    let area = rectangle_area(12.5, 4.0);
    println!("Rectangle area (12.5 x 4.0) = {area}");

    // 2. `if / else` used as an expression to pick a value
    let battery_percent = 18;
    let power_mode = if battery_percent < 20 {
        "🔋 Low-Power Saver"
    } else if battery_percent < 80 {
        "⚖️ Balanced"
    } else {
        "🚀 High Performance"
    };
    println!("Battery at {battery_percent}% -> Mode: {power_mode}\n");

    // 3. `loop` returning a computed value via `break value;`
    let mut counter = 1;
    let first_power_over_100 = loop {
        counter *= 2;
        if counter > 100 {
            break counter; // Hands `128` right out of the loop!
        }
    };
    println!("`loop` result — First power of 2 above 100: {first_power_over_100}");

    // 4. `while` loop for conditional countdowns
    let mut countdown = 3;
    print!("`while` launch sequence: ");
    while countdown > 0 {
        print!("{countdown}... ");
        countdown -= 1;
    }
    println!("Liftoff! 🚀\n");

    // 5. `for` loop over ranges (`1..=5`) and arrays
    println!("`for` loop — FizzBuzz mini demo (1..=6):");
    for n in 1..=6 {
        println!("  {n} -> {}", fizz_buzz_label(n));
    }
}

/// Calculates the area of a rectangle.
/// Notice the last line has NO semicolon — that expression IS the return value!
fn rectangle_area(width: f64, height: f64) -> f64 {
    width * height
}

/// Classic interview helper demonstrating clean `if / else` expressions.
#[allow(clippy::manual_is_multiple_of)] // Keep classic `%` operator clear for beginners & older Rust versions!
fn fizz_buzz_label(n: u32) -> &'static str {
    if n % 15 == 0 {
        "FizzBuzz"
    } else if n % 3 == 0 {
        "Fizz"
    } else if n % 5 == 0 {
        "Buzz"
    } else {
        "Number"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_area() {
        assert_eq!(rectangle_area(5.0, 3.0), 15.0);
    }

    #[test]
    fn test_fizz_buzz() {
        assert_eq!(fizz_buzz_label(3), "Fizz");
        assert_eq!(fizz_buzz_label(5), "Buzz");
        assert_eq!(fizz_buzz_label(15), "FizzBuzz");
        assert_eq!(fizz_buzz_label(7), "Number");
    }
}
