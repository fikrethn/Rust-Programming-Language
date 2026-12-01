// ============================================================================
// Module 06: Bulletproof Error Handling (`Result<T, E>`, `?`, Custom Errors)
// Run with: cargo run -p error-handling
// ============================================================================

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Structured domain error enum — every failure mode is explicit and testable!
#[derive(Debug, PartialEq)]
enum ConfigError {
    EmptyInput,
    NotANumber(ParseIntError),
    PortReserved(u16),
}

// 1. Human-friendly messages for users and logs (`println!("{err}")`)
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::EmptyInput => write!(f, "Configuration value cannot be empty"),
            ConfigError::NotANumber(source) => write!(f, "Invalid integer format ({source})"),
            ConfigError::PortReserved(port) => {
                write!(f, "Port {port} is reserved by the OS (choose 1024..=65535)")
            }
        }
    }
}

// 2. Mark `ConfigError` as an official standard Rust `Error`
impl Error for ConfigError {}

// 3. Teach `?` how to automatically convert `ParseIntError` into `ConfigError`!
impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        ConfigError::NotANumber(err)
    }
}

/// Basic recoverable division returning `Result<f64, &'static str>`
fn safe_divide(numerator: f64, denominator: f64) -> Result<f64, &'static str> {
    if denominator == 0.0 {
        return Err("Division by zero is undefined");
    }
    Ok(numerator / denominator)
}

/// Step 1: Parse raw text into a `u16` using automatic `?` conversion via `From`!
fn parse_raw_port(raw: &str) -> Result<u16, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    // Look how clean this is: `.parse::<u16>()?` automatically converts
    // `ParseIntError` into `ConfigError::NotANumber` thanks to `impl From`!
    let port = trimmed.parse::<u16>()?;
    Ok(port)
}

/// Step 2: Chain multiple fallible checks cleanly with `?`
fn load_server_port(raw: &str) -> Result<u16, ConfigError> {
    let port = parse_raw_port(raw)?;
    if port < 1024 {
        return Err(ConfigError::PortReserved(port));
    }
    Ok(port)
}

/// Bonus: `?` also works on `Option<T>` inside functions returning `Option`!
fn extract_domain_extension(email: &str) -> Option<&str> {
    let (_, domain) = email.split_once('@')?;
    let (_, ext) = domain.rsplit_once('.')?;
    if ext.is_empty() {
        None
    } else {
        Some(ext)
    }
}

fn main() {
    println!("=== 🛡️ Module 06: Bulletproof Error Handling ===\n");

    // Part 1: Basic `Result` handling with `match`
    println!("1️⃣ Basic `Result` with `safe_divide`:");
    for (a, b) in [(42.0, 6.0), (10.0, 0.0)] {
        match safe_divide(a, b) {
            Ok(quotient) => println!("   {a} / {b} = {quotient:.2}"),
            Err(reason) => println!("   {a} / {b} -> ❌ Handled gracefully: {reason}"),
        }
    }

    // Part 2: Multi-step validation pipeline using `?` and `ConfigError`
    println!("\n2️⃣ Chaining validations with `?` and custom `ConfigError`:");
    let test_inputs = ["8080", "   3000 ", "", "80", "99999", "not_a_port"];

    for input in test_inputs {
        match load_server_port(input) {
            Ok(port) => println!("   Input {input:<13?} -> ✅ Server bound to port {port}"),
            Err(err) => println!("   Input {input:<13?} -> ❌ Rejected: {err}"),
        }
    }

    // Part 3: Convenient fallback helpers (`.unwrap_or` and `.unwrap_or_else`)
    let port_a = load_server_port("bad").unwrap_or(9000);
    let port_b = load_server_port("22").unwrap_or_else(|err| {
        println!("\n3️⃣ `.unwrap_or_else` logged warning: '{err}' -> falling back to 8443");
        8443
    });
    println!("   Active ports after safe fallbacks: {port_a} & {port_b}");

    // Part 4: `?` on `Option<T>`
    println!("\n4️⃣ Using `?` on `Option<T>` chains:");
    for sample in ["ferris@rust-lang.org", "invalid-email", "admin@localhost"] {
        println!(
            "   '{sample}' -> top-level extension: {:?}",
            extract_domain_extension(sample)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_handles_zero() {
        assert_eq!(safe_divide(15.0, 3.0), Ok(5.0));
        assert!(safe_divide(1.0, 0.0).is_err());
    }

    #[test]
    fn validates_ports_properly() {
        assert_eq!(load_server_port("8080"), Ok(8080));
        assert_eq!(load_server_port("   "), Err(ConfigError::EmptyInput));
        assert_eq!(load_server_port("443"), Err(ConfigError::PortReserved(443)));
        assert!(matches!(
            load_server_port("abc"),
            Err(ConfigError::NotANumber(_))
        ));
    }

    #[test]
    fn option_question_mark_extracts_extension() {
        assert_eq!(extract_domain_extension("a@b.io"), Some("io"));
        assert_eq!(extract_domain_extension("no_at_symbol.com"), None);
    }
}
