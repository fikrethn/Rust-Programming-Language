// ============================================================================
// Module 08: Closures & Zero-Cost Iterator Pipelines
// Run this file with: cargo run -p iterators-and-closures
// ============================================================================

#[derive(Debug)]
struct InferenceJob {
    id: u32,
    tokens: u32,
    cached: bool,
}

fn main() {
    println!("=== ⚡ Module 08: Closures & Iterators ===\n");

    // 1. Closure capturing environment state (`threshold`)
    let threshold = 0.75;
    let is_confident = |score: f64| score >= threshold;
    println!(
        "Confidence check (0.82 >= {threshold}): {}",
        is_confident(0.82)
    );
    println!(
        "Confidence check (0.60 >= {threshold}): {}\n",
        is_confident(0.60)
    );

    // 2. Chaining `.iter()`, `.filter()`, `.map()`, and `.collect()`
    let raw_scores = [45, 82, 91, 67, 100, 73];
    let passing_bonuses: Vec<i32> = raw_scores
        .iter()
        .copied()
        .filter(|score| *score >= 70)
        .map(|score| (score + 5).min(100))
        .collect();

    println!("Raw scores      : {raw_scores:?}");
    println!("Passing (+bonus): {passing_bonuses:?}\n");

    // 3. Real-world data pipeline over structs (using `.filter()`, `.map()`, `.sum()`)
    let jobs = [
        InferenceJob {
            id: 1,
            tokens: 520,
            cached: false,
        },
        InferenceJob {
            id: 2,
            tokens: 180,
            cached: true,
        },
        InferenceJob {
            id: 3,
            tokens: 1_240,
            cached: false,
        },
        InferenceJob {
            id: 4,
            tokens: 90,
            cached: true,
        },
    ];

    let billable_tokens: u32 = jobs
        .iter()
        .filter(|job| !job.cached)
        .map(|job| {
            println!("  Billing uncached Job #{} ({} tokens)", job.id, job.tokens);
            job.tokens
        })
        .sum();

    println!("Total billable uncached tokens: {billable_tokens}");

    // 4. `.product()` and `.fold()` for custom single-pass aggregations
    let factorial_6: i32 = (1..=6).product();
    let pipeline_summary = ["tokenize", "embed", "infer"]
        .iter()
        .fold(String::from("start"), |acc, stage| {
            format!("{acc} -> {stage}")
        });
    println!("6! via `.product()` = {factorial_6}");
    println!("Pipeline via `.fold()` = {pipeline_summary}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn sum_of_even_squares() {
        let total: i32 = (1..=6).filter(|n| n % 2 == 0).map(|n| n * n).sum();
        // 2^2 + 4^2 + 6^2 = 4 + 16 + 36 = 56
        assert_eq!(total, 56);
    }
}
