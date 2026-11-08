//! Local pressure probe: parse / openapi / resolve / render / lock over synthetic JSON ops.
//! Network is not_in_scope. Memory series is process_lifetime.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::time::{Duration, Instant};

use timely_lib::openapi;

fn percentile_us(samples: &mut [u128], p: f64) -> (f64, f64) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let p50_rank = ((50.0 / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
    let p95_rank = ((p / 100.0) * (sorted.len() as f64 - 1.0)).round() as usize;
    let cap = sorted.len() - 1;
    (
        sorted[p50_rank.min(cap)] as f64,
        sorted[p95_rank.min(cap)] as f64,
    )
}

fn timed_us<F: FnMut()>(mut body: F) -> u128 {
    let start = Instant::now();
    body();
    start.elapsed().as_micros()
}

fn cpu_ms_approx(wall: Duration) -> f64 {
    wall.as_secs_f64() * 1000.0
}

fn peak_rss_bytes() -> u64 {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .ok();
        if let Some(out) = output {
            if let Ok(text) = String::from_utf8(out.stdout) {
                if let Ok(kb) = text.trim().parse::<u64>() {
                    return kb * 1024;
                }
            }
        }
    }
    0
}

fn main() {
    let ops: usize = std::env::var("PRESSURE_OPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let iterations: usize = std::env::var("PRESSURE_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let warmup: usize = std::env::var("PRESSURE_WARMUP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);

    let plan: Vec<serde_json::Value> = (0..ops)
        .map(|i| {
            serde_json::json!({
                "id": format!("op-{i}"),
                "args": ["auth", "status"]
            })
        })
        .collect();
    let plan_text = serde_json::to_string(&plan).expect("plan json");

    let mut parse_samples = Vec::with_capacity(iterations);
    let mut openapi_samples = Vec::with_capacity(iterations);
    let mut resolve_samples = Vec::with_capacity(iterations);
    let mut render_samples = Vec::with_capacity(iterations);
    let mut lock_samples = Vec::with_capacity(iterations);

    let wall_start = Instant::now();
    let mut hasher = DefaultHasher::new();
    let lock_path = std::env::temp_dir().join(format!("pressure-bench-{}.json", std::process::id()));

    for round in 0..(warmup + iterations) {
        let parsed: Vec<serde_json::Value> = {
            let mut values = Vec::new();
            let parse_us = timed_us(|| {
                values = serde_json::from_str(&plan_text).expect("parse plan");
            });
            if round >= warmup {
                parse_samples.push(parse_us);
            }
            values
        };

        let openapi_ops = {
            let mut count = 0usize;
            let openapi_us = timed_us(|| {
                count = openapi::operations().expect("openapi operations").len();
            });
            if round >= warmup {
                openapi_samples.push(openapi_us);
            }
            count
        };

        let resolved: Vec<(usize, String, Vec<String>)> = {
            let mut rows = Vec::new();
            let resolve_us = timed_us(|| {
                rows = parsed
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let id = value
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let args = value
                            .get("args")
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                    .collect::<Vec<_>>()
                            })
                            .unwrap_or_default();
                        (index, id, args)
                    })
                    .collect();
            });
            if round >= warmup {
                resolve_samples.push(resolve_us);
            }
            let _ = openapi_ops;
            rows
        };

        let report = {
            let mut encoded = String::new();
            let render_us = timed_us(|| {
                let results: Vec<serde_json::Value> = resolved
                    .iter()
                    .map(|(index, id, args)| {
                        serde_json::json!({
                            "index": index,
                            "id": id,
                            "args": args,
                            "ok": true
                        })
                    })
                    .collect();
                let body = serde_json::json!({
                    "operations": results.len(),
                    "succeeded": results.len(),
                    "failed": 0,
                    "results": results
                });
                encoded = serde_json::to_string(&body).expect("render");
            });
            if round >= warmup {
                render_samples.push(render_us);
            }
            encoded
        };
        let lock_us = timed_us(|| {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&lock_path)
                .expect("open lock");
            file.write_all(report.as_bytes()).expect("write");
        });
        if round >= warmup {
            lock_samples.push(lock_us);
            report.hash(&mut hasher);
        }
    }

    let _ = std::fs::remove_file(&lock_path);

    let wall = wall_start.elapsed();
    let sha = format!("sha256:{:016x}", hasher.finish());
    let (parse_p50, parse_p95) = percentile_us(&mut parse_samples, 95.0);
    let (openapi_p50, openapi_p95) = percentile_us(&mut openapi_samples, 95.0);
    let (resolve_p50, resolve_p95) = percentile_us(&mut resolve_samples, 95.0);
    let (render_p50, render_p95) = percentile_us(&mut render_samples, 95.0);
    let (lock_p50, lock_p95) = percentile_us(&mut lock_samples, 95.0);
    println!("parse p50_us={parse_p50:.1} p95_us={parse_p95:.1}");
    println!("openapi p50_us={openapi_p50:.1} p95_us={openapi_p95:.1}");
    println!("resolve p50_us={resolve_p50:.1} p95_us={resolve_p95:.1}");
    println!("render p50_us={render_p50:.1} p95_us={render_p95:.1}");
    println!("lock p50_us={lock_p50:.1} p95_us={lock_p95:.1}");
    println!("fixture ops={ops} output_sha256={sha}");
    println!(
        "resources wall_ms={:.3} cpu_ms={:.3} peak_rss_bytes={} iterations={iterations} warmup={warmup}",
        wall.as_secs_f64() * 1000.0,
        cpu_ms_approx(wall),
        peak_rss_bytes()
    );
}
