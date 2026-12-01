// ============================================================================
// Library Crate (`src/lib.rs`) for Module 09
// Demonstrates clean `pub mod` organization, field privacy, unit tests & doc-tests!
// ============================================================================

pub mod stats {
    /// Computes the arithmetic mean of a non-empty slice.
    ///
    /// # Example (Compiled & verified automatically by `cargo test`!)
    /// ```
    /// use modules_cargo_and_testing::stats::mean;
    /// assert_eq!(mean(&[10.0, 20.0, 30.0]), Some(20.0));
    /// assert_eq!(mean(&[]), None);
    /// ```
    pub fn mean(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        let sum: f64 = values.iter().sum();
        Some(sum / values.len() as f64)
    }

    /// Clamps `val` inside `[low, high]`. Panics if `low > high`.
    pub fn clamp(val: f64, low: f64, high: f64) -> f64 {
        assert!(low <= high, "invalid range: low must be <= high");
        val.max(low).min(high)
    }
}

pub mod text_utils {
    /// Converts `"Hello Rust World!"` into a clean URL slug `"hello-rust-world"`.
    ///
    /// ```
    /// use modules_cargo_and_testing::text_utils::slugify;
    /// assert_eq!(slugify("Rust & AI 101!"), "rust-ai-101");
    /// ```
    pub fn slugify(title: &str) -> String {
        title
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-')
            .collect::<String>()
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect::<Vec<String>>()
            .join("-")
    }

    /// Estimates reading time in minutes assuming ~200 words/minute (minimum 1 min for non-empty text).
    pub fn reading_time_minutes(body: &str) -> usize {
        let words = body.split_whitespace().count();
        if words == 0 {
            0
        } else {
            words.div_ceil(200)
        }
    }
}

pub mod security {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StrengthTier {
        Weak,
        Moderate,
        Strong,
    }

    /// Notice encapsulation: `score` is private so external callers cannot fake a Strong report!
    #[derive(Debug)]
    pub struct PasswordReport {
        score: u8,
        pub tier: StrengthTier,
        pub tips: Vec<&'static str>,
    }

    impl PasswordReport {
        pub fn score(&self) -> u8 {
            self.score
        }
    }

    pub fn audit_password(candidate: &str) -> PasswordReport {
        let mut score = 0_u8;
        let mut tips = Vec::new();

        if candidate.chars().count() >= 12 {
            score += 2;
        } else if candidate.chars().count() >= 8 {
            score += 1;
            tips.push("Use 12+ characters for stronger entropy");
        } else {
            tips.push("Password is shorter than 8 characters");
        }

        if candidate.chars().any(|c| c.is_ascii_uppercase())
            && candidate.chars().any(|c| c.is_ascii_lowercase())
        {
            score += 1;
        } else {
            tips.push("Mix both UPPERCASE and lowercase letters");
        }

        if candidate.chars().any(|c| c.is_ascii_digit()) {
            score += 1;
        } else {
            tips.push("Include at least one digit (0-9)");
        }

        if candidate.chars().any(|c| !c.is_alphanumeric()) {
            score += 1;
        } else {
            tips.push("Add a symbol (e.g. !, @, #, $)");
        }

        let tier = match score {
            0..=2 => StrengthTier::Weak,
            3..=4 => StrengthTier::Moderate,
            _ => StrengthTier::Strong,
        };

        PasswordReport { score, tier, tips }
    }
}

#[cfg(test)]
mod tests {
    use super::{security, stats, text_utils};

    #[test]
    fn mean_handles_values_and_empty_slice() {
        assert_eq!(stats::mean(&[2.0, 4.0, 6.0]), Some(4.0));
        assert_eq!(stats::mean(&[]), None);
    }

    #[test]
    #[should_panic(expected = "invalid range")]
    fn clamp_panics_on_inverted_bounds() {
        stats::clamp(5.0, 10.0, 2.0);
    }

    #[test]
    fn slugify_and_reading_time_work() {
        assert_eq!(
            text_utils::slugify("Why Rust Powers Modern AI!"),
            "why-rust-powers-modern-ai"
        );
        assert_eq!(text_utils::reading_time_minutes(""), 0);
        assert_eq!(text_utils::reading_time_minutes("short note"), 1);
    }

    #[test]
    fn password_auditor_scores_accurately() {
        let weak = security::audit_password("12345");
        assert_eq!(weak.tier, security::StrengthTier::Weak);

        let strong = security::audit_password("Ferris_Safe_2026!");
        assert_eq!(strong.tier, security::StrengthTier::Strong);
        assert_eq!(strong.score(), 5);
    }
}
