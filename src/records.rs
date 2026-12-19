use chrono::{Local, Months, NaiveDate};
use drivewren::field;
use serde_json::{json, Value as V};
use std::{fs, io, path::Path};
pub fn now() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S %:z").to_string()
}
pub fn save(path: &Path, v: &V) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(v)?)?;
    fs::rename(tmp, path)
}
pub fn history(dir: &Path) -> Vec<V> {
    let mut rows = vec![];
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(".run") {
            if let Ok(v) = serde_json::from_slice::<V>(&fs::read(e.path()).unwrap_or_default()) {
                rows.push(v)
            }
        }
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r["stamp"].as_i64()));
    rows
}
pub fn schedule(rows: &[V], id: &V, months: u32) -> String {
    for r in rows {
        if &r["id"] == id && r["mode"] == "verify" && r["verified"] == true {
            if let Some(date) = field(r, "end")
                .get(..10)
                .and_then(|x| x.parse::<NaiveDate>().ok())
            {
                if let Some(next) = date.checked_add_months(Months::new(months)) {
                    return format!(
                        "Last verified   {date}      Next   {next}  {}",
                        if next < Local::now().date_naive() {
                            "OVERDUE"
                        } else {
                            ""
                        }
                    );
                }
            }
        }
    }
    "No successful verification yet • Due now".into()
}
pub fn describe(d: &V) -> String {
    format!(
        "{} {}   /   /dev/{}\nSerial   {}     •     {:.2} GB     •     {}     •     {}",
        field(d, "vendor"),
        field(d, "model"),
        field(d, "name"),
        field(d, "serial"),
        d["size"].as_f64().unwrap_or_default() / 1e9,
        field(d, "tran").to_uppercase(),
        match d["rota"].as_bool() {
            Some(true) => "HDD (reported rotational)",
            Some(false) => "SSD / flash",
            _ => "Unknown",
        }
    )
}
pub fn report(dir: &Path, r: &V) -> Result<(), Box<dyn std::error::Error>> {
    let pdf = cairo::PdfSurface::new(595., 842., dir.join(format!("{}.pdf", r["stamp"])))?;
    let c = cairo::Context::new(&pdf)?;
    let put = |y: f64, size: f64, s: &str| -> Result<(), cairo::Error> {
        c.set_font_size(size);
        let w = c.text_extents(s)?.width();
        if w > 505. {
            c.set_font_size(size * 505. / w)
        }
        c.move_to(44., y);
        c.show_text(s)
    };
    c.set_source_rgb(0.02, 0.36, 0.34);
    put(65., 26., "DriveWren    /    Maintenance record")?;
    put(
        91.,
        11.,
        &format!(
            "WrenLuma    •    Refresh. Verify. Preserve.       v{}       Created {}",
            env!("CARGO_PKG_VERSION"),
            now()
        ),
    )?;
    let f = |k| field(r, k);
    let body = format!(
        "{}   /   {}    {}",
        f("result"),
        f("mode").to_uppercase(),
        if r["demo"] == true {
            "SIMULATED DATA"
        } else {
            ""
        }
    );
    put(141., 18., &body)?;
    c.set_source_rgb(0.1, 0.16, 0.22);
    let lines=format!("{}\nHardware ID   {}\n{}\n\nStarted   {}\nFinished   {}     /     {} seconds\nRead   {} bytes     /     {} bytes total\n{}\n\nSMART before    {}\nSMART after       {}\n\n{}\nForced rewrite   Disabled    •    Physical media refresh cannot be guaranteed\n\n{}\nKeep an independent backup. A full read cannot detect silent file corruption.\nIf errors appear, preserve recoverable data before further testing.",
describe(&r["disk"]),f("id"),r["notes"].as_str().unwrap_or(""),f("start"),f("end"),r["seconds"],r["bytes"],r["disk"]["size"],f("errors"),f("before"),f("after"),f("schedule"),f("reason"));
    for (i, line) in lines.lines().enumerate() {
        put(186. + i as f64 * 28., 11., line)?
    }
    put(
        793.,
        10.,
        "DriveWren   /   Read-only maintenance                                     1  of  1",
    )?;
    c.show_page()?;
    pdf.finish();
    pdf.status()?;
    Ok(())
}
pub fn outcome(done: bool, cancel: bool, failed: bool, before: &str, after: &str) -> V {
    let status = if cancel {
        "Incomplete"
    } else if failed {
        "Failed"
    } else if !done {
        "Incomplete"
    } else if [before, after].iter().any(|s| s.starts_with("FAILED")) {
        "Failed"
    } else if !before.starts_with("Passed") || !after.starts_with("Passed") {
        "Warning"
    } else {
        "Passed"
    };
    json!(status)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        let rows = [
            json!({"id":"x","verified":false,"mode":"verify","end":"2025-01-01"}),
            json!({"id":"x","verified":true,"mode":"verify","end":"2023-08-31"}),
        ];
        assert!(schedule(&rows, &json!("x"), 6).contains("2024-02-29"));
        assert_eq!(outcome(false, true, false, "", ""), "Incomplete");
        assert_eq!(outcome(false, false, true, "", ""), "Failed");
        assert_eq!(outcome(true, false, false, "Unknown", "Unknown"), "Warning")
    }
    #[test]
    fn persistence() {
        let dir = std::env::temp_dir().join(format!("dw-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let v = json!({"stamp":1,"result":"Incomplete"});
        save(&dir.join("1.run"), &v).unwrap();
        assert_eq!(history(&dir), vec![v.clone()]);
        report(&dir, &v).unwrap();
        assert!(fs::read(dir.join("1.pdf")).unwrap().starts_with(b"%PDF"));
        fs::remove_dir_all(dir).unwrap()
    }
}
