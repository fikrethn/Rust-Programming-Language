// ============================================================================
// Hands-On Example: Web User Registration Form Parser & Validator
// Run with: cargo run -p error-handling --example user_registration_parser
// ============================================================================

use std::fmt;

#[derive(Debug, PartialEq)]
struct VerifiedUser {
    username: String,
    email: String,
    age: u8,
}

#[derive(Debug, PartialEq)]
enum SignupError {
    InvalidUsername(&'static str),
    InvalidEmail(&'static str),
    InvalidAgeFormat(String),
    UnderageUser(u8),
    WeakPassword(&'static str),
}

impl fmt::Display for SignupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignupError::InvalidUsername(msg) => write!(f, "Username error: {msg}"),
            SignupError::InvalidEmail(msg) => write!(f, "Email error: {msg}"),
            SignupError::InvalidAgeFormat(raw) => write!(f, "Age '{raw}' must be a whole number"),
            SignupError::UnderageUser(age) => {
                write!(f, "Users must be at least 13 years old (got {age})")
            }
            SignupError::WeakPassword(msg) => write!(f, "Password error: {msg}"),
        }
    }
}

fn validate_username(raw: &str) -> Result<String, SignupError> {
    let trimmed = raw.trim();
    if trimmed.len() < 3 || trimmed.len() > 20 {
        return Err(SignupError::InvalidUsername(
            "must be between 3 and 20 characters",
        ));
    }
    if !trimmed.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(SignupError::InvalidUsername(
            "only letters, digits, and '_' are allowed",
        ));
    }
    Ok(trimmed.to_lowercase())
}

fn validate_email(raw: &str) -> Result<String, SignupError> {
    let trimmed = raw.trim();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(SignupError::InvalidEmail("missing '@' symbol"));
    };
    if local.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return Err(SignupError::InvalidEmail(
            "must look like 'name@example.com'",
        ));
    }
    Ok(trimmed.to_lowercase())
}

fn validate_age(raw: &str) -> Result<u8, SignupError> {
    let trimmed = raw.trim();
    let age = trimmed
        .parse::<u8>()
        .map_err(|_| SignupError::InvalidAgeFormat(trimmed.to_string()))?;
    if age < 13 {
        return Err(SignupError::UnderageUser(age));
    }
    Ok(age)
}

fn validate_password(raw: &str) -> Result<(), SignupError> {
    if raw.chars().count() < 8 {
        return Err(SignupError::WeakPassword("must be at least 8 characters"));
    }
    if !raw.chars().any(|c| c.is_ascii_digit()) {
        return Err(SignupError::WeakPassword("must contain at least one digit"));
    }
    Ok(())
}

/// Notice how `?` chains all 4 independent field validators effortlessly!
fn register_user(
    username: &str,
    email: &str,
    age_str: &str,
    password: &str,
) -> Result<VerifiedUser, SignupError> {
    let clean_username = validate_username(username)?;
    let clean_email = validate_email(email)?;
    let age = validate_age(age_str)?;
    validate_password(password)?;

    Ok(VerifiedUser {
        username: clean_username,
        email: clean_email,
        age,
    })
}

fn main() {
    println!("============================================================");
    println!("📝 Web Signup Form Validator (`?` Chaining Showcase)");
    println!("============================================================\n");

    let submissions = [
        ("Ferris_Dev", "Ferris@Rust-Lang.org", "24", "SafeMem2026!"),
        ("ab", "ferris@rust-lang.org", "24", "SafeMem2026!"),
        ("ferris_dev", "missing_at_sign.com", "24", "SafeMem2026!"),
        ("ferris_dev", "ferris@rust-lang.org", "ten", "SafeMem2026!"),
        ("ferris_dev", "ferris@rust-lang.org", "10", "SafeMem2026!"),
        ("ferris_dev", "ferris@rust-lang.org", "24", "nodigits"),
    ];

    for (idx, (u, e, a, p)) in submissions.iter().enumerate() {
        print!("Submission #{}: ({u:?}, {e:?}, age={a:?}) -> ", idx + 1);
        match register_user(u, e, a, p) {
            Ok(user) => println!("✅ Created {user:?}"),
            Err(err) => println!("❌ {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_signup_and_rejects_bad_fields() {
        let ok = register_user("Rust_Fan", "fan@example.com", "19", "secret99");
        assert_eq!(
            ok,
            Ok(VerifiedUser {
                username: "rust_fan".to_string(),
                email: "fan@example.com".to_string(),
                age: 19,
            })
        );
        assert_eq!(
            register_user("Rust_Fan", "fan@example.com", "9", "secret99"),
            Err(SignupError::UnderageUser(9))
        );
    }
}
