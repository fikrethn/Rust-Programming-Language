// ============================================================================
// Module 06: Error Handling with `Result<T, E>`, `?`, and Custom Errors
// Run this file with: cargo run -p error-handling
// ============================================================================

use std::fmt;

/// Custom domain error enum — crystal clear for callers and logs!
#[derive(Debug, PartialEq)]
enum ConfigError {
    EmptyInput,
    InvalidNumber(String),
    PortReserved(u16),
}

// Implementing `Display` lets our error print human-friendly messages
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::EmptyInput => write!(f, "Configuration value cannot be empty"),
            ConfigError::InvalidNumber(raw) => write!(f, "'{raw}' is not a valid port number"),
            ConfigError::PortReserved(port) => {
                write!(f, "Port {port} is reserved by OS (< 1024)")
            }
        }
    }
}

/// Step 1: Parse text into a `u16` port number
fn parse_raw_port(raw: &str) -> Result<u16, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    trimmed
        .parse::<u16>()
        .map_err(|_| ConfigError::InvalidNumber(trimmed.to_string()))
}

/// Step 2: Chain validation cleanly using the `?` operator!
fn load_server_port(raw: &str) -> Result<u16, ConfigError> {
    let port = parse_raw_port(raw)?; // Returns early automatically if `Err`!
    if port < 1024 {
        return Err(ConfigError::PortReserved(port));
    }
    Ok(port)
}

fn main() {
    println!("=== 🛡️ Module 06: Bulletproof Error Handling ===\n");

    let test_inputs = ["8080", "   3000 ", "", "80", "not_a_port"];

    for input in test_inputs {
        match load_server_port(input) {
            Ok(port) => println!("  Input {input:<12?} -> ✅ Bound server to port {port}"),
            Err(err) => println!("  Input {input:<12?} -> ❌ Rejected: {err}"),
        }
    }

    // Handy fallback helper: `.unwrap_or(default)`
    let fallback_port = load_server_port("bad_value").unwrap_or(9000);
    println!("\nFallback demo with `.unwrap_or(9000)` -> Using safe port {fallback_port}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ports_properly() {
        assert_eq!(load_server_port("8080"), Ok(8080));
        assert_eq!(load_server_port(""), Err(ConfigError::EmptyInput));
        assert_eq!(load_server_port("443"), Err(ConfigError::PortReserved(443)));
        assert_eq!(
            load_server_port("abc"),
            Err(ConfigError::InvalidNumber("abc".to_string()))
        );
    }
}
