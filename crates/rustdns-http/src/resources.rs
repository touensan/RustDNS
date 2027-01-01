//! Linux host samples. Keep one bounded, private snapshot across service restarts.
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, process::Command, sync::Mutex, time::Duration};

#[derive(Clone, Serialize, Deserialize)]
struct Sample {
    time: i64,
    cpu: Option<f64>,
    memory: Option<[u64; 2]>,
    disk: Option<[u64; 2]>,
}

static HISTORY: Mutex<Vec<Sample>> = Mutex::new(Vec::new());

fn counters(text: &str) -> Option<(u64, u64)> {
    let mut fields = text.lines().next()?.split_whitespace();
    if fields.next()? != "cpu" { return None; }
    // guest and guest_nice are already included in user and nice.
    let values = fields.take(8).map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok()?;
    Some((values.iter().sum(), values.get(3)? + values.get(4)?))
}

fn usage(old: (u64,u64), new: (u64,u64)) -> Option<f64> {
    let elapsed = new.0.checked_sub(old.0)?;
    let busy = elapsed.checked_sub(new.1.checked_sub(old.1)?)?;
    (elapsed > 0).then(|| (busy as f64 * 1000.0 / elapsed as f64).round() / 10.0)
}

fn memory(text: &str) -> Option<[u64; 2]> {
    let field = |key: &str| text.lines().find_map(|s| s.strip_prefix(key))?.split_whitespace().next()?.parse::<u64>().ok();
    let total = field("MemTotal:")?;
    Some([total.checked_sub(field("MemAvailable:")?)? * 1024, total * 1024])
}

fn disk(dir: &Path) -> Option<[u64; 2]> {
    let result = Command::new("/usr/bin/df").env_clear().env("LC_ALL","C")
        .args(["-k", "--output=used,size", "--"]).arg(dir).output().ok()?;
    if !result.status.success() { return None; }
    let mut fields = std::str::from_utf8(&result.stdout).ok()?.lines().nth(1)?.split_whitespace();
    let mut bytes = || fields.next()?.parse::<u64>().ok()?.checked_mul(1024);
    Some([bytes()?, bytes()?])
}

fn read_cpu() -> Option<(u64,u64)> {
    counters(&fs::read_to_string("/proc/stat").ok()?)
}

pub fn start(dir: PathBuf) {
    std::thread::spawn(move || {
        let path = dir.join("host-metrics.json");
        let tmp = dir.join("host-metrics.tmp");
        let mut points: Vec<Sample> = fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut prior = read_cpu();
        std::thread::sleep(Duration::from_secs(1));
        loop {
            let time = chrono::Utc::now().timestamp();
            let current = read_cpu();
            let cpu = prior.zip(current).and_then(|(a,b)| usage(a,b));
            prior = current;
            points.retain(|p| p.time > time - 86400 && p.time < time);
            points.push(Sample {
                time, cpu,
                memory: fs::read_to_string("/proc/meminfo").ok().and_then(|s| memory(&s)),
                disk: disk(&dir),
            });
            if points.len() > 1440 { points.drain(..points.len()-1440); }
            HISTORY.lock().unwrap().clone_from(&points);
            if let Ok(bytes) = serde_json::to_vec(&points) {
                if fs::write(&tmp,bytes).and_then(|_|fs::rename(&tmp,&path)).is_err() {
                    tracing::warn!("cannot persist host metrics");
                }
            }
            std::thread::sleep(Duration::from_secs(60));
        }
    });
}

pub(crate) fn history() -> serde_json::Value {
    serde_json::json!(HISTORY.lock().unwrap().clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_metrics() {
        assert_eq!(counters("cpu  10 5 5 70 5 2 2 1 8 1\ncpu0 0"), Some((100,75)));
        assert_eq!(usage((100,75),(200,100)),Some(75.0));
        assert_eq!(usage((100,75),(100,75)),None);
        assert_eq!(usage((100,75),(90,60)),None);
        assert_eq!(memory("MemTotal: 100 kB\nMemAvailable: 60 kB"),Some([40960,102400]));
        assert!(memory("MemTotal: 100 kB").is_none());
    }
}
