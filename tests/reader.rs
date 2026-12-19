use std::{fs, process::Command};
#[test]
fn no_privileges_or_write_modes() {
    let reader = env!("CARGO_BIN_EXE_drivewren-reader");
    assert!(!Command::new(reader)
        .arg("erase")
        .status()
        .unwrap()
        .success());
    if unsafe { libc::geteuid() } != 0 {
        assert!(!Command::new(reader)
            .args(["verify", "fake", "1", "demo", "4096"])
            .status()
            .unwrap()
            .success())
    }
}
#[test]
fn disposable_image() {
    let path = std::env::temp_dir().join(format!("dw-{}.img", std::process::id()));
    let f = fs::File::create_new(&path).unwrap();
    f.set_len(4194304).unwrap();
    drop(f);
    let mut steps = vec![];
    assert!(
        drivewren::scan(fs::File::open(&path).unwrap(), 4194304, |n| {
            steps.push(n);
            true
        })
        .unwrap()
    );
    assert_eq!(steps, vec![1048576, 2097152, 3145728, 4194304]);
    fs::remove_file(path).unwrap();
}
