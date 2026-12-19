use crate::records::*;
use drivewren::{field, smart};
use serde_json::{json, Value as V};
use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
        Arc,
    },
    time::{Duration, Instant},
};
pub const READER: &str = "/usr/lib/drivewren/drivewren-reader";
pub fn run(
    dir: PathBuf,
    d: V,
    mode: &str,
    months: u32,
    notes: String,
    stop: Arc<AtomicBool>,
    tx: Sender<(f64, String)>,
) -> io::Result<()> {
    let start = Instant::now();
    let stamp = chrono::Local::now().timestamp_micros();
    let demo = d["demo"] == true;
    let size = d["size"].as_u64().unwrap_or_default();
    let path = dir.join(format!("{stamp}.run"));
    let mut log = fs::File::create(dir.join(format!("{stamp}.log")))?;
    let mut r = json!({"stamp":stamp,"disk":d,"id":d["id"],"demo":demo,"start":now(),"mode":mode,"result":"Incomplete","notes":notes,"bytes":0,"reason":"Interrupted • completion unknown","errors":"Block errors not assessed","schedule":schedule(&history(&dir),&d["id"],months)});
    save(&path, &r)?;
    let mut done = false;
    let mut error = false;
    let mut n = 0u64;
    let mut last = Instant::now();
    let mut event = |line: &str| -> io::Result<()> {
        if let Some(s) = line.strip_prefix("READ ") {
            n = s.parse().unwrap_or_default();
            if last.elapsed() < Duration::from_millis(200) && n < size {
                return Ok(());
            }
            last = Instant::now();
            let secs = start.elapsed().as_secs_f64().max(0.001);
            let rate = n as f64 / secs;
            let _ = tx.send((
                n as f64 / size as f64,
                format!(
                    "Verifying   •   {:.0} s   •   {:.1} MB/s   •   {:.0} s remaining",
                    secs,
                    rate / 1e6,
                    size.saturating_sub(n) as f64 / rate
                ),
            ));
        } else if let Some(s) = line.strip_prefix("SMART ") {
            let key = if r.get("before").is_some() {
                "after"
            } else {
                "before"
            };
            r[key] = json!(smart(&serde_json::from_str(s).unwrap_or_default()));
        } else if line == "DONE" {
            done = true
        } else if line.starts_with("ERROR ") {
            error = true;
            r["errors"]=json!(format!("Read failed in chunk starting at byte {n} • {line} • exact bad block count unknown"))
        }
        writeln!(log, "{} {line}", now())
    };
    let result = (|| -> io::Result<bool> {
        if demo {
            let sample = r#"SMART {"smart_status":{"passed":true},"temperature":{"current":32},"power_on_time":{"hours":814}}"#;
            event(sample)?;
            if mode == "verify" {
                drivewren::scan(io::repeat(0), size, |bytes| {
                    std::thread::sleep(Duration::from_millis(35));
                    event(&format!("READ {bytes}")).is_ok() && !stop.load(Ordering::Relaxed)
                })?;
                event(sample)?
            }
            event("DONE")?;
            return Ok(true);
        }
        let mut child = Command::new("/usr/bin/pkexec")
            .args([
                READER,
                mode,
                field(&d, "id"),
                field(&d, "seq"),
                field(&d, "name"),
                &size.to_string(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log_for(&dir, stamp)?))
            .spawn()?;
        for l in BufReader::new(child.stdout.take().unwrap()).lines() {
            if stop.load(Ordering::Relaxed) {
                child.stdin.take();
            }
            event(&l?)?
        }
        Ok(child.wait()?.success())
    })();
    let cancel = stop.load(Ordering::Relaxed);
    done = done && matches!(result, Ok(true)) && (mode == "health" || n == size);
    if mode == "health" {
        r["after"] = r["before"].clone()
    }
    r["result"] = outcome(done, cancel, error, field(&r, "before"), field(&r, "after"));
    r["verified"] = json!(done && !cancel && mode == "verify" && r["result"] == "Passed");
    r["end"] = json!(now());
    r["seconds"] = json!(start.elapsed().as_secs());
    r["bytes"] = json!(n);
    if done && mode == "verify" && !cancel {
        r["errors"] = json!("0 unreadable blocks observed • 0 read errors")
    }
    r["reason"] = json!(if cancel {
        "Stopped by user"
    } else if error {
        "Read error • check logs and backups"
    } else if !done {
        "Check authorization, helper installation and device connection. See log."
    } else if r["result"] != "Passed" {
        "Review SMART data and USB passthrough. Schedule unchanged."
    } else if mode == "health" {
        "Single SMART snapshot • no surface scan"
    } else {
        "Full logical read completed"
    });
    let mut rows = history(&dir);
    rows.insert(0, r.clone());
    r["schedule"] = json!(schedule(&rows, &d["id"], months));
    if let Err(e) = result {
        writeln!(log, "{e}")?
    }
    save(&path, &r)?;
    report(&dir, &r).map_err(|e| io::Error::other(e.to_string()))?;
    let _ = tx.send((
        if done && !cancel { 1. } else { 0. },
        format!("{}   •   {}", field(&r, "result"), field(&r, "reason")),
    ));
    Ok(())
}
fn log_for(dir: &std::path::Path, stamp: i64) -> io::Result<fs::File> {
    fs::File::create(dir.join(format!("{stamp}.stderr")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_simulation_preserves_incomplete_record() {
        let dir = std::env::temp_dir().join(format!("dw-stop-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let (tx, _rx) = std::sync::mpsc::channel();
        run(
            dir.clone(),
            json!({"id":"simulation","demo":true,"size":2097152}),
            "verify",
            6,
            "".into(),
            Arc::new(AtomicBool::new(true)),
            tx,
        )
        .unwrap();
        let row = &history(&dir)[0];
        assert_eq!(row["result"], "Incomplete");
        assert_eq!(row["verified"], false);
        assert!(dir.join(format!("{}.pdf", row["stamp"])).exists());
        fs::remove_dir_all(dir).unwrap()
    }
}
