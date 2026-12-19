use serde_json::{json, Value as V};
use std::{
    fs,
    io::{self, Read},
    process::Command,
};
pub fn disks() -> Result<Vec<V>, String> {
    let p = Command::new("/usr/bin/lsblk")
        .args([
            "-Jbo",
            "NAME,TYPE,WWN,SERIAL,MODEL,VENDOR,TRAN,ROTA,SIZE,MAJ:MIN,MOUNTPOINTS",
        ])
        .output()
        .map_err(|_| "Install util-linux (lsblk)")?;
    if !p.status.success() {
        return Err("lsblk failed – check util-linux".into());
    }
    let data: V = serde_json::from_slice(&p.stdout).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for mut d in data["blockdevices"]
        .as_array()
        .ok_or("Invalid device list")?
        .clone()
    {
        if d["type"] != "disk" {
            continue;
        }
        let name = d["name"].as_str().unwrap_or("");
        if !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        let seq = fs::read_to_string(format!("/sys/block/{name}/diskseq")).unwrap_or_default();
        d["seq"] = json!(seq.trim());
        d["id"] = json!(identity(&d));
        out.push(d)
    }
    Ok(out)
}
pub fn field<'a>(v: &'a V, k: &str) -> &'a str {
    v[k].as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Unknown")
}
pub fn identity(d: &V) -> String {
    for k in ["wwn", "serial"] {
        let s = field(d, k);
        if s != "Unknown" && s.trim_start_matches("0x").chars().any(|c| c != '0') {
            return if k == "wwn" {
                s.into()
            } else {
                format!("{} / {}", field(d, "model"), s)
            };
        }
    }
    String::new()
}
pub fn active(d: &V) -> bool {
    d["mountpoints"]
        .as_array()
        .is_some_and(|m| m.iter().any(|x| !x.is_null()))
        || d["children"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x["type"] != "part" || active(x)))
        || fs::read_dir(format!("/sys/class/block/{}/holders", field(d, "name")))
            .map(|mut x| x.next().is_some())
            .unwrap_or(true)
}
pub fn smart(v: &V) -> String {
    let health = match v["smart_status"]["passed"].as_bool() {
        Some(false) => "FAILED",
        Some(true) if v["smartctl"]["exit_status"].as_u64().unwrap_or(0) != 0 => "Warning",
        Some(true) => "Passed",
        _ => "Unknown • SMART or USB passthrough unavailable",
    };
    let num = |x: &V| x.as_u64().map(|n| n.to_string()).unwrap_or("—".into());
    let life = v["nvme_smart_health_information_log"]["percentage_used"]
        .as_u64()
        .map(|n| format!("{}%", 100u64.saturating_sub(n)))
        .unwrap_or("—".into());
    format!(
        "{health}   {} °C   {} h   Endurance left ~{life}",
        num(&v["temperature"]["current"]),
        num(&v["power_on_time"]["hours"])
    )
}
pub fn scan(
    mut input: impl Read,
    size: u64,
    mut progress: impl FnMut(u64) -> bool,
) -> io::Result<bool> {
    let mut mem = vec![0u8; 1048576 + 4096];
    let offset = mem.as_ptr().align_offset(4096);
    let mut n = 0;
    while n < size {
        let len = (size - n).min(1048576) as usize;
        input.read_exact(&mut mem[offset..offset + len])?;
        n += len as u64;
        if !progress(n) {
            return Ok(false);
        }
    }
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protections() {
        assert!(active(&json!({"mountpoints":["/"]})));
        assert!(active(&json!({"children":[{"type":"crypt"}]})));
        assert_eq!(identity(&json!({"name":"sda"})), "");
        assert_eq!(identity(&json!({"wwn":"abc","name":"sdb"})), "abc")
    }
    #[test]
    fn telemetry() {
        assert!(smart(&json!({})).starts_with("Unknown"));
        assert!(smart(&json!({"smart_status":{"passed":true},"nvme_smart_health_information_log":{"percentage_used":9}})).contains("91%"))
    }
    #[test]
    fn reads() {
        let mut count = 0;
        assert!(scan(io::repeat(0), 1048577, |n| {
            count = n;
            true
        })
        .unwrap());
        assert_eq!(count, 1048577);
        assert!(!scan(io::repeat(0), 20, |_| false).unwrap());
        assert!(scan(io::empty(), 512, |_| true).is_err())
    }
}
