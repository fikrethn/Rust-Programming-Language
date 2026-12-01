// ============================================================================
// Hands-On Example: HTTP Access Log Analytics with Zero Manual Loops
// Run with: cargo run -p iterators-and-closures --example server_log_analytics
// ============================================================================

#[derive(Debug, PartialEq)]
struct AccessRecord<'a> {
    method: &'a str,
    endpoint: &'a str,
    status: u16,
    latency_ms: u32,
}

/// Parses `"GET /api/models 200 14"` into `Some(AccessRecord)`, skipping corrupted lines!
fn parse_log_line(line: &str) -> Option<AccessRecord<'_>> {
    let mut parts = line.split_whitespace();
    let method = parts.next()?;
    let endpoint = parts.next()?;
    let status = parts.next()?.parse::<u16>().ok()?;
    let latency_ms = parts.next()?.parse::<u32>().ok()?;
    Some(AccessRecord {
        method,
        endpoint,
        status,
        latency_ms,
    })
}

fn main() {
    println!("============================================================");
    println!("📊 HTTP Server Access Log Analytics (Iterator Pipeline)");
    println!("============================================================\n");

    let raw_logs = [
        "GET  /api/health       200 2",
        "POST /api/chat/stream  200 145",
        "CORRUPTED_LINE_WITHOUT_STATUS",
        "POST /api/chat/stream  503 1200",
        "GET  /api/models       200 9",
        "POST /api/embeddings   200 38",
        "POST /api/chat/stream  500 890",
    ];

    // Parse all valid records cleanly in one `.filter_map()` pass!
    let records: Vec<AccessRecord<'_>> = raw_logs
        .iter()
        .filter_map(|line| parse_log_line(line))
        .collect();

    let total = records.len();
    let server_errors = records.iter().filter(|r| r.status >= 500).count();
    let avg_latency = records.iter().map(|r| r.latency_ms as f64).sum::<f64>() / total as f64;
    let slowest = records.iter().max_by_key(|r| r.latency_ms);

    println!("Valid records parsed : {total} (1 malformed line safely skipped)");
    println!(
        "5xx Server Error Rate: {:.1}% ({server_errors}/{total})",
        (server_errors as f64 / total as f64) * 100.0
    );
    println!("Average Latency      : {avg_latency:.1} ms");
    if let Some(worst) = slowest {
        println!(
            "Slowest Request      : {} {} -> {} ({} ms)",
            worst.method, worst.endpoint, worst.status, worst.latency_ms
        );
    }

    println!("\n🚨 Failing Endpoints (status >= 500):");
    for err_req in records.iter().filter(|r| r.status >= 500) {
        println!(
            "   • [{}] {} ({} ms)",
            err_req.status, err_req.endpoint, err_req.latency_ms
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_and_skips_malformed_lines() {
        assert_eq!(
            parse_log_line("GET /v1/ping 200 3"),
            Some(AccessRecord {
                method: "GET",
                endpoint: "/v1/ping",
                status: 200,
                latency_ms: 3,
            })
        );
        assert_eq!(parse_log_line("BROKEN LINE"), None);
    }
}
