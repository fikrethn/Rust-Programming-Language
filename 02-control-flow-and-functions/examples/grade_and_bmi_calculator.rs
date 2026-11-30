// ============================================================================
// Real-World Example 2: Academic Grade & Health BMI Dual Calculator 🎓🩺
// Run with:
//     cargo run -p control-flow-and-functions --example grade_and_bmi_calculator
//
// Concepts demonstrated:
//   • Multi-branch `if / else if / else` expressions returning tuples & labels
//   • Early `return` guard clauses catching impossible exam scores or heights
//   • `for` loop with `continue` to compute a valid class average
//   • Reusable mathematical helper functions (cm -> m, BMI, healthy weight range)
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  🎓 PART 1: STUDENT EXAM GRADE & HONORS EVALUATOR");
    println!("============================================================\n");

    // Sample roster: (Student Name, Numeric Score out of 100.0, Extra Credit Completed?)
    // Notice " Typo Entry" has score `108.0` to demonstrate early guard validation!
    let roster = [
        ("Amara", 96.5, true),
        ("Kenji", 88.0, true),
        ("Sofia", 74.5, false),
        ("Liam", 62.0, false),
        ("Noah", 49.0, true),
        ("TypoRecord", 108.0, false),
    ];

    let mut valid_score_sum = 0.0;
    let mut valid_student_count: u32 = 0;

    for (name, raw_score, did_extra_credit) in roster {
        if !is_valid_score(raw_score) {
            println!(
                "  ⚠️  {name:<11} | Score {raw_score:>5.1} -> Skipped (must be between 0.0 and 100.0)"
            );
            continue; // Jump straight to the next student in the roster!
        }

        // Apply a +2.0 bonus if extra credit was completed, capped cleanly at 100.0
        let final_score = apply_extra_credit(raw_score, did_extra_credit);
        let (letter, gpa) = score_to_letter_and_gpa(final_score);
        let remark = academic_remark(final_score, did_extra_credit);

        valid_score_sum += final_score;
        valid_student_count += 1;

        println!(
            "  • {name:<11} | Raw: {raw_score:>5.1} -> Final: {final_score:>5.1} | Grade: {letter:<2} ({gpa:.1} GPA) | {remark}"
        );
    }

    if valid_student_count > 0 {
        let class_avg = valid_score_sum / f64::from(valid_student_count);
        let (avg_letter, _) = score_to_letter_and_gpa(class_avg);
        println!(
            "\n📊 Class Summary: {valid_student_count} valid exams | Average: {class_avg:.2}% (Grade {avg_letter})\n"
        );
    }

    println!("============================================================");
    println!("  🩺 PART 2: STEP-BY-STEP HEALTH BMI CALCULATOR");
    println!("============================================================\n");

    // Sample profiles: (Profile Label, Height in cm, Weight in kg)
    let profiles = [
        ("Runner Alex", 175.0, 68.5),
        ("Student Maya", 162.0, 46.0),
        ("Powerlifter Sam", 180.0, 89.0),
        ("Invalid Sensor", 0.0, 70.0),
    ];

    for (label, height_cm, weight_kg) in profiles {
        println!("👤 Profile: {label} ({height_cm:.0} cm, {weight_kg:.1} kg)");

        let bmi = calculate_bmi(height_cm, weight_kg);
        if bmi <= 0.0 {
            println!("   ❌ Error: Height and weight must both be greater than zero.\n");
            continue;
        }

        let category = bmi_category(bmi);
        let (min_healthy_kg, max_healthy_kg) = healthy_weight_window_kg(height_cm);

        println!(
            "   1. Convert height : {height_cm:.0} cm ÷ 100 = {:.2} m",
            height_cm / 100.0
        );
        println!(
            "   2. Compute BMI    : {weight_kg:.1} ÷ ({:.2})² = {bmi:.1}",
            height_cm / 100.0
        );
        println!("   3. WHO Category   : {category}");
        println!(
            "   4. Normal BMI (18.5–24.9) range for {height_cm:.0} cm: {min_healthy_kg:.1} kg – {max_healthy_kg:.1} kg\n"
        );
    }
}

// ============================================================================
// PART 1 HELPERS: GRADES, EXTRA CREDIT & HONORS REMARKS
// ============================================================================

/// Returns `true` only when `score` sits inside the inclusive range `0.0..=100.0`.
fn is_valid_score(score: f64) -> bool {
    (0.0..=100.0).contains(&score)
}

/// Adds +2.0 points when `extra_credit` is `true`, capped at `100.0` maximum.
fn apply_extra_credit(score: f64, extra_credit: bool) -> f64 {
    let boosted = if extra_credit { score + 2.0 } else { score };
    if boosted > 100.0 {
        100.0
    } else {
        boosted
    }
}

/// Maps a numeric percentage (`0.0..=100.0`) to a `(Letter, GPA)` tuple.
/// Notice how the entire `if / else if / else` chain is the function's tail expression!
fn score_to_letter_and_gpa(score: f64) -> (&'static str, f64) {
    if score >= 93.0 {
        ("A", 4.0)
    } else if score >= 90.0 {
        ("A-", 3.7)
    } else if score >= 80.0 {
        ("B", 3.0)
    } else if score >= 70.0 {
        ("C", 2.0)
    } else if score >= 60.0 {
        ("D", 1.0)
    } else {
        ("F", 0.0)
    }
}

/// Generates a personalized advisor remark using boolean operators (`&&`).
fn academic_remark(final_score: f64, did_extra_credit: bool) -> &'static str {
    if final_score >= 95.0 && did_extra_credit {
        "🌟 President's Honors (with Extra Credit!)"
    } else if final_score >= 90.0 {
        "🏅 Dean's Honors List"
    } else if final_score >= 70.0 {
        "✅ Good Academic Standing"
    } else if final_score >= 60.0 {
        "📘 Passing — Office Hours Recommended"
    } else {
        "🛟 Retake & 1-on-1 Tutoring Scheduled"
    }
}

// ============================================================================
// PART 2 HELPERS: BODY MASS INDEX (BMI) & HEALTHY WEIGHT RANGE
// ============================================================================

/// Calculates Body Mass Index (`weight_kg / height_m^2`).
/// Uses an early `return 0.0;` guard clause if height or weight is non-positive.
fn calculate_bmi(height_cm: f64, weight_kg: f64) -> f64 {
    if height_cm <= 0.0 || weight_kg <= 0.0 {
        return 0.0; // 🚪 Early guard return prevents division by zero!
    }

    let height_m = height_cm / 100.0;
    weight_kg / (height_m * height_m)
}

/// Classifies a BMI score according to standard adult reference ranges.
fn bmi_category(bmi: f64) -> &'static str {
    if bmi < 18.5 {
        "🔹 Underweight (< 18.5)"
    } else if bmi < 25.0 {
        "🟢 Normal Weight (18.5 – 24.9)"
    } else if bmi < 30.0 {
        "🟡 Overweight (25.0 – 29.9)"
    } else {
        "🟠 Obesity (>= 30.0)"
    }
}

/// Computes the `(min_kg, max_kg)` corresponding to a BMI of `18.5..=24.9`.
fn healthy_weight_window_kg(height_cm: f64) -> (f64, f64) {
    if height_cm <= 0.0 {
        return (0.0, 0.0);
    }
    let height_m_sq = (height_cm / 100.0) * (height_cm / 100.0);
    (18.5 * height_m_sq, 24.9 * height_m_sq)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_validation_and_extra_credit_cap() {
        assert!(is_valid_score(0.0));
        assert!(is_valid_score(100.0));
        assert!(!is_valid_score(-1.0));
        assert!(!is_valid_score(100.5));

        // Capped at 100.0 even with +2.0 bonus
        assert!((apply_extra_credit(99.0, true) - 100.0).abs() < 1e-9);
        assert!((apply_extra_credit(85.0, false) - 85.0).abs() < 1e-9);
    }

    #[test]
    fn test_letter_grades() {
        assert_eq!(score_to_letter_and_gpa(95.0), ("A", 4.0));
        assert_eq!(score_to_letter_and_gpa(91.0), ("A-", 3.7));
        assert_eq!(score_to_letter_and_gpa(83.0), ("B", 3.0));
        assert_eq!(score_to_letter_and_gpa(52.0), ("F", 0.0));
    }

    #[test]
    fn test_bmi_calculation_and_categories() {
        // Guard against zero height
        assert_eq!(calculate_bmi(0.0, 70.0), 0.0);

        // 175 cm (1.75 m), 70 kg -> 70 / 3.0625 = 22.857...
        let bmi = calculate_bmi(175.0, 70.0);
        assert!((bmi - 22.857_142_857).abs() < 1e-6);
        assert_eq!(bmi_category(bmi), "🟢 Normal Weight (18.5 – 24.9)");
        assert_eq!(bmi_category(17.2), "🔹 Underweight (< 18.5)");
        assert_eq!(bmi_category(27.4), "🟡 Overweight (25.0 – 29.9)");
        assert_eq!(bmi_category(31.0), "🟠 Obesity (>= 30.0)");
    }
}
