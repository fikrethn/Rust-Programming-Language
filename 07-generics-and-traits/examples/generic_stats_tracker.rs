// ============================================================================
// Hands-On Example: Generic Telemetry Window & Lifetime Log Highlighter
// Run with: cargo run -p generics-and-traits --example generic_stats_tracker
// ============================================================================

/// Generic sliding window tracker that works over `i32`, `u64`, `f64`, etc.!
struct MetricWindow<T> {
    name: String,
    samples: Vec<T>,
}

impl<T: Copy + PartialOrd> MetricWindow<T> {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            samples: Vec::new(),
        }
    }

    fn record(&mut self, value: T) {
        self.samples.push(value);
    }

    fn min_and_max(&self) -> Option<(T, T)> {
        let first = *self.samples.first()?;
        let mut min_val = first;
        let mut max_val = first;
        for &item in &self.samples[1..] {
            if item < min_val {
                min_val = item;
            }
            if item > max_val {
                max_val = item;
            }
        }
        Some((min_val, max_val))
    }
}

/// Zero-copy log highlight tied to the lifetime `'a` of the raw log buffer!
#[derive(Debug, PartialEq)]
struct LogHighlight<'a> {
    keyword: &'a str,
    matched_line: &'a str,
}

fn find_first_matching_line<'a>(log_text: &'a str, keyword: &'a str) -> Option<LogHighlight<'a>> {
    for line in log_text.lines() {
        if line.contains(keyword) {
            return Some(LogHighlight {
                keyword,
                matched_line: line,
            });
        }
    }
    None
}

fn main() {
    println!("============================================================");
    println!("📈 Generic Telemetry Tracker & Lifetime Log Highlighter");
    println!("============================================================\n");

    // 1. Same generic `MetricWindow<T>` used for `f64` CPU temps AND `u32` RPS!
    let mut cpu_temps: MetricWindow<f64> = MetricWindow::new("CPU Die Temp (°C)");
    for t in [54.2, 61.8, 72.4, 58.9] {
        cpu_temps.record(t);
    }

    let mut req_per_sec: MetricWindow<u32> = MetricWindow::new("HTTP Requests/sec");
    for rps in [1_200, 3_450, 2_890, 980] {
        req_per_sec.record(rps);
    }

    println!(
        "• {} -> (min, max) = {:?}",
        cpu_temps.name,
        cpu_temps.min_and_max()
    );
    println!(
        "• {} -> (min, max) = {:?}\n",
        req_per_sec.name,
        req_per_sec.min_and_max()
    );

    // 2. Zero-copy `LogHighlight<'a>` referencing a borrowed server log
    let raw_logs = "\
INFO  09:00:01 Server booted on 0.0.0.0:8080
WARN  09:04:12 High memory pressure (84% RAM)
ERROR 09:05:00 Upstream GPU worker timed out";

    if let Some(alert) = find_first_matching_line(raw_logs, "ERROR") {
        println!(
            "🔍 Zero-copy lifetime highlight [{}]:\n   \"{}\"",
            alert.keyword, alert.matched_line
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_window_tracks_min_and_max() {
        let mut w = MetricWindow::new("test");
        assert_eq!(w.min_and_max(), None);
        for v in [10, 4, 25, 9] {
            w.record(v);
        }
        assert_eq!(w.min_and_max(), Some((4, 25)));
    }

    #[test]
    fn lifetime_highlighter_borrows_cleanly() {
        let log = "INFO ok\nERROR disk full";
        let hit = find_first_matching_line(log, "ERROR").unwrap();
        assert_eq!(hit.matched_line, "ERROR disk full");
    }
}
