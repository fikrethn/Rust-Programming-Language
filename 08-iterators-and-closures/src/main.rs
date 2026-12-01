// ============================================================================
// Module 08: Closures & Zero-Cost Iterator Pipelines
// Run with: cargo run -p iterators-and-closures
// ============================================================================

#[derive(Debug)]
struct InferenceJob {
    id: u32,
    tokens: u32,
    cached: bool,
}

fn main() {
    println!("=== ⚡ Module 08: Closures & Zero-Cost Iterators ===\n");

    // 1. Immutable-capture closure (`Fn`) vs Mutable-capture closure (`FnMut`)
    let threshold = 0.75;
    let is_confident = |score: f64| score >= threshold;
    println!("1️⃣ Closures capturing variables:");
    println!("   0.82 >= {threshold}? {}", is_confident(0.82));

    let mut invocation_count = 0;
    let mut next_ticket = || {
        invocation_count += 1;
        format!("TICKET-{invocation_count:03}")
    };
    println!(
        "   Mutable closure calls: {}, {}\n",
        next_ticket(),
        next_ticket()
    );

    // 2. `.iter()` + `.filter()` + `.map()` + `.collect()`
    let raw_scores = [45, 82, 91, 67, 100, 73];
    let passing_with_curve: Vec<i32> = raw_scores
        .iter()
        .copied()
        .filter(|&score| score >= 70)
        .map(|score| (score + 5).min(100))
        .collect();

    println!("2️⃣ Iterator filter + map pipeline:");
    println!("   Raw scores         : {raw_scores:?}");
    println!("   Passing (+5 curve) : {passing_with_curve:?}\n");

    // 3. `.filter_map()` cleanly parses valid strings and skips junk in ONE pass!
    let messy_inputs = ["42", "oops", "  108 ", "", "-7"];
    let clean_numbers: Vec<i32> = messy_inputs
        .iter()
        .filter_map(|raw| raw.trim().parse::<i32>().ok())
        .collect();
    println!("3️⃣ `.filter_map()` over {messy_inputs:?} -> {clean_numbers:?}\n");

    // 4. `.enumerate()` and `.zip()`
    let stages = ["Tokenize", "Embed", "Generate"];
    let durations_ms = [2, 8, 45];
    println!("4️⃣ Pairing two arrays with `.zip()` + `.enumerate()`:");
    for (step_idx, (stage, ms)) in stages.iter().zip(durations_ms.iter()).enumerate() {
        println!("   Step #{}: {:<10} took {ms}ms", step_idx + 1, stage);
    }

    // 5. Struct pipeline + `.sum()`, `.product()`, and `.fold()`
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
            println!(
                "\n   Billing uncached Job #{} ({} tokens)",
                job.id, job.tokens
            );
            job.tokens
        })
        .sum();

    let factorial_6: i32 = (1..=6).product();
    let breadcrumb = stages
        .iter()
        .fold(String::from("Request"), |acc, s| format!("{acc} -> {s}"));

    println!("\n5️⃣ Consumers summary:");
    println!("   Billable tokens : {billable_tokens}");
    println!("   6! (`.product`) : {factorial_6}");
    println!("   `.fold()` trail : {breadcrumb}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn sum_of_even_squares() {
        let total: i32 = (1..=6).filter(|n| n % 2 == 0).map(|n| n * n).sum();
        assert_eq!(total, 56);
    }

    #[test]
    fn filter_map_skips_invalid_numbers() {
        let nums: Vec<u32> = ["10", "bad", "20"]
            .iter()
            .filter_map(|s| s.parse::<u32>().ok())
            .collect();
        assert_eq!(nums, vec![10, 20]);
    }
}
