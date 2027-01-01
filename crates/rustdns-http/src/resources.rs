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

fn record(points: &mut Vec<Sample>, sample: Sample) {
    // A peer may sample a few seconds later but acquire the file lock first.
    points.retain(|p| p.time > sample.time.saturating_sub(86400)
        && p.time <= sample.time.saturating_add(5));
    if let Err(index) = points.binary_search_by_key(&sample.time, |p| p.time) {
        points.insert(index, sample);
    }
    if points.len() > 1440 { points.drain(..points.len()-1440); }
}

fn read_snapshot(path: &Path) -> std::io::Result<Vec<Sample>> {
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        tracing::warn!(%error, "invalid host metrics snapshot, starting empty");
        Vec::new()
    }))
}

fn persist(dir: &Path, sample: Sample) -> std::io::Result<Vec<Sample>> {
    // Older releases overwrite their own snapshot without taking a lock.
    let path = dir.join("host-metrics-v2.json");
    let guard = fs::OpenOptions::new().create(true).truncate(false).write(true)
        .open(dir.join("host-metrics.lock"))?;
    guard.lock()?;
    let mut points = match read_snapshot(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound =>
            match read_snapshot(&dir.join("host-metrics.json")) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                result => result?,
            },
        result => result?,
    };
    record(&mut points, sample);
    let tmp = dir.join(format!("host-metrics-{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec(&points)?)?;
    fs::rename(tmp, path)?;
    Ok(points)
}

fn update(dir: &Path, sample: Sample, history: &Mutex<Vec<Sample>>) {
    match persist(dir, sample.clone()) {
        Ok(points) => *history.lock().unwrap() = points,
        Err(error) => {
            tracing::warn!(%error, "cannot persist host metrics");
            record(&mut history.lock().unwrap(), sample);
        }
    }
}

pub fn start(dir: PathBuf, stop: tokio::sync::watch::Receiver<bool>) {
    std::thread::spawn(move || {
        let mut prior = read_cpu();
        std::thread::sleep(Duration::from_secs(1));
        while !*stop.borrow() {
            let time = chrono::Utc::now().timestamp();
            let current = read_cpu();
            let cpu = prior.zip(current).and_then(|(a,b)| usage(a,b));
            prior = current;
            let sample = Sample {
                time, cpu,
                memory: fs::read_to_string("/proc/meminfo").ok().and_then(|s| memory(&s)),
                disk: disk(&dir),
            };
            update(&dir, sample, &HISTORY);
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
    fn sample(time: i64) -> Sample {
        Sample { time, cpu: None, memory: None, disk: None }
    }

    fn check_recovery(bytes: &[u8]) {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let path = dir.join("host-metrics-v2.json");
        fs::write(&path, bytes).unwrap();
        assert_eq!(persist(&dir, sample(10)).unwrap().len(), 1);
        assert_eq!(read_snapshot(&path).unwrap()[0].time, 10);
        assert_eq!(persist(&dir, sample(70)).unwrap().len(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_snapshot_recovers() { check_recovery(b""); }

    #[test]
    fn corrupt_snapshot_recovers() { check_recovery(b"[{"); }

    #[test]
    fn clock_rollback_preserves_recent_peer_sample() {
        let mut points = vec![sample(10), sample(63), sample(123)];
        record(&mut points, sample(60));
        assert_eq!(points.iter().map(|p| p.time).collect::<Vec<_>>(), [10, 60, 63]);
    }

    #[test]
    fn read_failure_preserves_memory_history() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(dir.join("host-metrics-v2.json")).unwrap();
        let history = Mutex::new(vec![sample(10)]);
        assert!(persist(&dir, sample(70)).is_err());
        update(&dir, sample(70), &history);
        assert_eq!(history.lock().unwrap().iter().map(|p| p.time).collect::<Vec<_>>(), [10, 70]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn snapshots_merge_and_leave_legacy_file_alone() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let old = dir.join("host-metrics.json");
        let bytes = serde_json::to_vec(&[sample(1)]).unwrap();
        fs::write(&old, &bytes).unwrap();
        assert_eq!(persist(&dir, sample(2)).unwrap().len(), 2);
        assert_eq!(persist(&dir, sample(2)).unwrap().len(), 2);
        assert_eq!(persist(&dir, sample(3)).unwrap().len(), 3);
        assert_eq!(fs::read(old).unwrap(), bytes);
        fs::remove_dir_all(dir).unwrap();
    }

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
