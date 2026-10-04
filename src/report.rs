use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Debug, Clone)]
pub struct Hop {
    pub ttl: u8,
    pub ip: Option<String>,
    pub hostname: Option<String>,
    pub avg_rtt_ms: f64,
    pub lost: u8,
    pub reached: bool,
}

#[derive(Serialize, Debug, Clone)]
pub struct TraceReport {
    pub timestamp: String,
    pub target: String,
    pub method: String,
    pub hops: Vec<Hop>,
}

pub fn print_report(report: &TraceReport) {
    println!("\n→ Трассировка до {} ({})", report.target, report.method);
    for hop in &report.hops {
        let ip = hop.ip.as_deref().unwrap_or("???");
        let host = hop.hostname.as_deref().unwrap_or("");
        let color = if hop.lost == 0 { "\x1b[32m" }
        else if hop.lost < 3 { "\x1b[33m" }
        else { "\x1b[31m" };
        println!("{color}#{:<2} {:<15} {:<30} {:.2}ms ({}/{})\x1b[0m",
                 hop.ttl, ip, host, hop.avg_rtt_ms, hop.lost, 3);
    }
}

pub fn diff_reports(a: &TraceReport, b: &TraceReport) -> Vec<String> {
    let mut diffs = vec![];
    let max = a.hops.len().max(b.hops.len());
    for i in 0..max {
        let hop_a = a.hops.get(i);
        let hop_b = b.hops.get(i);

        if hop_a.is_none() || hop_b.is_none() ||
            hop_a.map(|h| &h.ip) != hop_b.map(|h| &h.ip) {
            diffs.push(format!("Изменение на хопе {}: {:?} → {:?}", i+1, hop_a, hop_b));
        }
    }
    diffs
}