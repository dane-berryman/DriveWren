use drivewren::*;
use serde_json::Value;
use std::{
    env,
    fs::OpenOptions,
    os::unix::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    process::Command,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    if unsafe { libc::geteuid() } != 0
        || a.len() != 6
        || !matches!(a[1].as_str(), "verify" | "health")
    {
        return Err("Invalid reader request".into());
    }
    let list = disks()?;
    let mut matches = list.iter().filter(|d| d["id"] == a[2]);
    let d = matches.next().ok_or("Device missing")?;
    if matches.next().is_some()
        || a[2].is_empty()
        || a[3].is_empty()
        || d["seq"] != a[3]
        || d["name"] != a[4]
        || d["size"].to_string() != a[5]
    {
        return Err("Ambiguous or changed device".into());
    }
    let path = format!("/dev/{}", a[4]);
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECT)
        .open(&path)?;
    let dev = file.metadata()?.rdev();
    let mut seq = 0u64;
    if format!("{}:{}", libc::major(dev), libc::minor(dev)) != d["maj:min"]
        || unsafe { libc::ioctl(file.as_raw_fd(), 0x80081280u64 as _, &mut seq) } != 0
        || seq.to_string() != a[3]
    {
        return Err("Disk generation changed".into());
    }
    let health = || {
        let p = Command::new("/usr/bin/timeout")
            .env_clear()
            .env("PATH", "/usr/sbin:/usr/bin")
            .args([
                "30",
                "/usr/sbin/smartctl",
                "-d",
                match field(d, "tran") {
                    "nvme" => "nvme",
                    "sata" | "ata" => "ata",
                    "usb" => "sat,auto",
                    _ => "auto",
                },
                "-a",
                "-j",
                &format!("/proc/{}/fd/{}", std::process::id(), file.as_raw_fd()),
            ])
            .output();
        let v = p
            .ok()
            .and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok())
            .unwrap_or_default();
        println!("SMART {v}")
    };
    health();
    if a[1] == "verify" {
        let complete = scan(&file, d["size"].as_u64().ok_or("No size")?, |n| {
            println!("READ {n}");
            let mut fd = libc::pollfd {
                fd: 0,
                events: libc::POLLIN,
                revents: 0,
            };
            unsafe { libc::poll(&mut fd, 1, 0) == 0 }
        })
        .map_err(|e| {
            println!("ERROR {e}");
            e
        })?;
        if !complete {
            return Ok(());
        }
        health()
    }
    println!("DONE");
    Ok(())
}
