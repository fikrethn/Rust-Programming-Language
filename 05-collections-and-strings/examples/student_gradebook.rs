// ============================================================================
// 🎓 Real-World Example 2: Multilingual Classroom Gradebook
// Run with:  cargo run -p collections-and-strings --example student_gradebook
// Test with: cargo test -p collections-and-strings --example student_gradebook
// ============================================================================

use std::collections::HashMap;

/// Maps each student's UTF-8 name (`String`) to their list of exam scores (`Vec<u32>`).
type Gradebook = HashMap<String, Vec<u32>>;

/// Computed summary row for one student.
#[derive(Debug, PartialEq)]
struct StudentReport {
    name: String,
    exam_count: usize,
    average: f64,
    letter_grade: char,
}

fn main() {
    println!("==============================================================");
    println!("🎓 Multilingual Classroom Gradebook (HashMap<String, Vec<u32>>)");
    println!("==============================================================\n");

    let mut gradebook: Gradebook = HashMap::new();

    // Record multiple exam scores per student (UTF-8 international names work natively!):
    record_score(&mut gradebook, "Ayşe Yılmaz", 94);
    record_score(&mut gradebook, "Ayşe Yılmaz", 98);
    record_score(&mut gradebook, "Ayşe Yılmaz", 92);

    record_score(&mut gradebook, "Kenji Takahashi (高橋健二)", 88);
    record_score(&mut gradebook, "Kenji Takahashi (高橋健二)", 91);
    record_score(&mut gradebook, "Kenji Takahashi (高橋健二)", 85);

    record_score(&mut gradebook, "Sofía Hernández", 96);
    record_score(&mut gradebook, "Sofía Hernández", 99);
    record_score(&mut gradebook, "Sofía Hernández", 95);

    record_score(&mut gradebook, "Liam O'Connor", 76);
    record_score(&mut gradebook, "Liam O'Connor", 82);
    record_score(&mut gradebook, "Liam O'Connor", 79);

    // Build sorted summary table and highlight the top performer:
    let reports = build_class_report(&gradebook);
    print_summary_table(&reports, &gradebook);

    if let Some(top) = find_top_performer(&gradebook) {
        println!(
            "🏆 Top Performer: {} with a {:.2} average (Grade {})!",
            top.name, top.average, top.letter_grade
        );
    }
}

/// Appends `score` to `student`'s exam list, creating an empty `Vec<u32>` first if new.
fn record_score(gradebook: &mut Gradebook, student: &str, score: u32) {
    gradebook
        .entry(student.trim().to_string())
        .or_default() // Creates `Vec::new()` if this student isn't in the map yet!
        .push(score);
}

/// Computes the arithmetic mean of a student's scores, or `None` if empty.
fn average_score(scores: &[u32]) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    let total: u64 = scores.iter().map(|&s| u64::from(s)).sum();
    Some(total as f64 / scores.len() as f64)
}

/// Converts a numeric average into a traditional letter grade.
fn letter_grade(avg: f64) -> char {
    if avg >= 90.0 {
        'A'
    } else if avg >= 80.0 {
        'B'
    } else if avg >= 70.0 {
        'C'
    } else if avg >= 60.0 {
        'D'
    } else {
        'F'
    }
}

/// Builds a list of `StudentReport`s sorted from highest average to lowest.
fn build_class_report(gradebook: &Gradebook) -> Vec<StudentReport> {
    let mut reports = Vec::with_capacity(gradebook.len());

    for (name, scores) in gradebook {
        if let Some(avg) = average_score(scores) {
            reports.push(StudentReport {
                name: name.clone(),
                exam_count: scores.len(),
                average: avg,
                letter_grade: letter_grade(avg),
            });
        }
    }

    // Sort highest average first; break ties alphabetically by name:
    reports.sort_by(|a, b| {
        b.average
            .total_cmp(&a.average)
            .then_with(|| a.name.cmp(&b.name))
    });
    reports
}

/// Finds the student with the highest average across the entire gradebook.
fn find_top_performer(gradebook: &Gradebook) -> Option<StudentReport> {
    build_class_report(gradebook).into_iter().next()
}

/// Pads a UTF-8 string by **character count** (instead of byte count) so columns align nicely.
fn pad_utf8_right(text: &str, width_chars: usize) -> String {
    let char_len = text.chars().count();
    let padding = width_chars.saturating_sub(char_len);
    format!("{text}{}", " ".repeat(padding))
}

/// Prints a formatted classroom report table.
fn print_summary_table(reports: &[StudentReport], gradebook: &Gradebook) {
    println!(
        "{} | {:^7} | {:^9} | {:^5} | Raw Scores",
        pad_utf8_right("Student Name (UTF-8)", 28),
        "Exams",
        "Average",
        "Grade"
    );
    println!("{}", "-".repeat(78));

    for report in reports {
        let raw_scores = gradebook
            .get(&report.name)
            .map(|scores| format!("{scores:?}"))
            .unwrap_or_default();

        println!(
            "{} | {:^7} | {:>8.2}% | {:^5} | {}",
            pad_utf8_right(&report.name, 28),
            report.exam_count,
            report.average,
            report.letter_grade,
            raw_scores
        );
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_multiple_scores_for_utf8_names() {
        let mut book = Gradebook::new();
        record_score(&mut book, "Ayşe", 90);
        record_score(&mut book, "Ayşe", 100);
        record_score(&mut book, "Sofía", 95);

        assert_eq!(book.get("Ayşe"), Some(&vec![90, 100]));
        assert_eq!(book.get("Sofía"), Some(&vec![95]));
    }

    #[test]
    fn computes_averages_and_identifies_top_performer() {
        let mut book = Gradebook::new();
        record_score(&mut book, "Ayşe", 91);
        record_score(&mut book, "Ayşe", 95); // avg 93.0
        record_score(&mut book, "Kenji", 84);
        record_score(&mut book, "Kenji", 88); // avg 86.0
        record_score(&mut book, "Sofía", 98);
        record_score(&mut book, "Sofía", 100); // avg 99.0

        let top = find_top_performer(&book).expect("gradebook is non-empty");
        assert_eq!(top.name, "Sofía");
        assert!((top.average - 99.0).abs() < 1e-6);
        assert_eq!(top.letter_grade, 'A');
    }

    #[test]
    fn empty_scores_return_none_safely() {
        assert_eq!(average_score(&[]), None);
    }
}
