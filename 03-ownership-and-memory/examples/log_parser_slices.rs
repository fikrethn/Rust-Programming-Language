// ============================================================================
// 🪵 Real-World Example 2: Zero-Copy Server Log Parser (`&str` & `&mut String`)
//
// Run this parser:
//   cargo run -p ownership-and-memory --example log_parser_slices
//
// Run its unit tests:
//   cargo test -p ownership-and-memory --example log_parser_slices
// ============================================================================
//
// Why do high-performance servers, databases, and cloud routers love Rust?
// Because **Slices (`&str`)** let you parse millions of log lines per second
// by handing out tiny `(pointer, length)` windows into the raw log buffer —
// allocating ZERO new `String`s on the Heap!
//
// And when you DO need to scrub sensitive secrets before saving logs to disk,
// an exclusive mutable borrow (`&mut String`) lets you redact tokens in-place!
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  🪵 Zero-Copy Server Log Parser & Secret Token Redactor");
    println!("============================================================\n");

    let raw_logs = [
        "[2026-11-30 19:00:01] INFO api_gateway: Request started for /checkout",
        "[2026-11-30 19:00:02] ERROR auth_service: Invalid token token=sk_live_998877",
        "[2026-11-30 19:00:04] WARN rate_limiter: Slow client ip=10.0.0.42",
        "[2026-11-30 19:00:05] ERROR billing_worker: Card declined token=tok_secret_abc123",
    ];

    // ------------------------------------------------------------------------
    // 1. ZERO-COPY PARSING WITH `&str` SLICES (0 Heap Allocations!)
    // ------------------------------------------------------------------------
    println!("1️⃣ Parsing Log Lines Using Zero-Copy `&str` Windows:");
    for line in &raw_logs {
        if let Some((timestamp, level, service, message)) = parse_log_line(line) {
            println!(
                "   🕒 [{timestamp}] | Level: {level:<5} | Svc: {service:<14} | Msg: {message}"
            );
        }
    }
    println!();

    // ------------------------------------------------------------------------
    // 2. COUNTING ERRORS ACROSS A SLICE OF LOG LINES (`&[&str]`)
    // ------------------------------------------------------------------------
    let error_total = count_logs_by_level(&raw_logs, "ERROR");
    let warn_total = count_logs_by_level(&raw_logs, "WARN");
    println!("2️⃣ Log Summary (Borrowed `&[&str]` Slice):");
    println!("   🚨 ERROR count : {error_total}");
    println!("   ⚠️ WARN count  : {warn_total}\n");

    // ------------------------------------------------------------------------
    // 3. SCRUBBING SENSITIVE TOKENS IN-PLACE (`&mut String`)
    // ------------------------------------------------------------------------
    // Before archiving logs to disk, we join them into one owned `String` buffer
    // and pass `&mut log_archive` to redact every `token=...` secret in-place!
    let mut log_archive = raw_logs.join("\n");
    redact_tokens_in_place(&mut log_archive);

    println!("3️⃣ Sanitized Log Buffer (`&mut String` In-Place Redaction):");
    for clean_line in log_archive.lines() {
        println!("   🔒 {clean_line}");
    }
}

/// Parses a log line formatted like:
/// `"[2026-11-30 19:00:01] ERROR auth_service: Invalid token"`
/// into `(timestamp, level, service, message)` using ONLY `&str` slices!
///
/// Every returned `&str` points directly inside `line` — zero Heap allocations!
pub fn parse_log_line(line: &str) -> Option<(&str, &str, &str, &str)> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') {
        return None;
    }

    // 1. Window over the timestamp inside `[...]`
    let close_bracket = trimmed.find("] ")?;
    let timestamp = &trimmed[1..close_bracket];

    // 2. Window over the severity level (`INFO`, `WARN`, `ERROR`)
    let after_timestamp = &trimmed[close_bracket + 2..];
    let space_after_level = after_timestamp.find(' ')?;
    let level = &after_timestamp[..space_after_level];

    // 3. Window over `service` and `message` separated by `": "`
    let after_level = &after_timestamp[space_after_level + 1..];
    let colon_pos = after_level.find(": ")?;
    let service = &after_level[..colon_pos];
    let message = &after_level[colon_pos + 2..];

    Some((timestamp, level, service, message))
}

/// Counts how many lines in a borrowed slice (`&[&str]`) match `target_level`.
pub fn count_logs_by_level(lines: &[&str], target_level: &str) -> usize {
    let mut matches = 0;
    for &line in lines {
        if let Some((_, level, _, _)) = parse_log_line(line) {
            if level == target_level {
                matches += 1;
            }
        }
    }
    matches
}

/// Mutably borrows an owned `String` buffer (`&mut String`) and replaces every
/// `token=<secret>` value with `token=[REDACTED]` directly inside the buffer.
pub fn redact_tokens_in_place(log_buffer: &mut String) {
    let prefix = "token=";
    let mask = "[REDACTED]";
    let mut search_start = 0;

    while let Some(rel_pos) = log_buffer[search_start..].find(prefix) {
        let secret_start = search_start + rel_pos + prefix.len();
        let secret_len = log_buffer[secret_start..]
            .find(char::is_whitespace)
            .unwrap_or(log_buffer.len() - secret_start);
        let secret_end = secret_start + secret_len;

        log_buffer.replace_range(secret_start..secret_end, mask);
        search_start = secret_start + mask.len();
    }
}

// ============================================================================
// 🧪 Unit Tests
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_log_line_zero_copy() {
        let raw = "[2026-11-30 19:00:01] ERROR auth_service: Invalid token";
        let parsed = parse_log_line(raw);
        assert_eq!(
            parsed,
            Some((
                "2026-11-30 19:00:01",
                "ERROR",
                "auth_service",
                "Invalid token"
            ))
        );
    }

    #[test]
    fn test_parse_malformed_log_returns_none() {
        assert_eq!(parse_log_line("not a bracketed log line"), None);
        assert_eq!(parse_log_line("[2026-11-30] MISSING_COLON_SEPARATOR"), None);
    }

    #[test]
    fn test_count_logs_by_level() {
        let sample = [
            "[2026-11-30 19:00:01] ERROR auth_service: Invalid token",
            "[2026-11-30 19:00:02] INFO web: Healthcheck OK",
            "[2026-11-30 19:00:03] ERROR db_pool: Connection timeout",
        ];
        assert_eq!(count_logs_by_level(&sample, "ERROR"), 2);
        assert_eq!(count_logs_by_level(&sample, "INFO"), 1);
        assert_eq!(count_logs_by_level(&sample, "DEBUG"), 0);
    }

    #[test]
    fn test_redact_tokens_in_place() {
        let mut buffer = String::from(
            "[2026-11-30 19:00:01] ERROR auth: Failed token=secret_123 retry\n\
             [2026-11-30 19:00:02] ERROR billing: Declined token=live_xyz",
        );
        redact_tokens_in_place(&mut buffer);
        assert!(!buffer.contains("secret_123"));
        assert!(!buffer.contains("live_xyz"));
        assert!(buffer.contains("token=[REDACTED] retry"));
        assert!(buffer.ends_with("token=[REDACTED]"));
    }
}
