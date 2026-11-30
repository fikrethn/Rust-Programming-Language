// ============================================================================
// Library Crate (`src/lib.rs`) for Module 09
// Reusable logic organized into clean `pub mod` namespaces + unit & doc tests!
// ============================================================================

pub mod stats {
    /// Computes the arithmetic mean of a non-empty slice.
    ///
    /// # Example (Tested automatically by `cargo test`!)
    /// ```
    /// use modules_cargo_and_testing::stats::mean;
    /// assert_eq!(mean(&[10.0, 20.0, 30.0]), Some(20.0));
    /// ```
    pub fn mean(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        let sum: f64 = values.iter().sum();
        Some(sum / values.len() as f64)
    }

    /// Clamps a value between `[low, high]`. Panics if `low > high`.
    pub fn clamp(val: f64, low: f64, high: f64) -> f64 {
        assert!(low <= high, "invalid range: low must be <= high");
        val.max(low).min(high)
    }
}

pub mod text_utils {
    /// Converts `"Hello Rust World!"` into a URL-friendly slug `"hello-rust-world"`.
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
}

#[cfg(test)]
mod tests {
    use super::{stats, text_utils};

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
    fn slugify_formats_clean_urls() {
        assert_eq!(
            text_utils::slugify("Why Rust Powers Modern AI!"),
            "why-rust-powers-modern-ai"
        );
    }
}
