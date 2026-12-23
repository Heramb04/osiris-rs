use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
fn replay(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_osiris-supervisor"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
#[test]
fn recovery_requires_a_new_start() {
    let out = replay(include_str!("../fixtures/recovery.txt"));
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    for line in [
        "13s Locked(Hot) worker=false",
        "14s Locked(Hot) worker=false ack denied(Cooling)",
        "24s Disarmed worker=false ack ok",
        "25s Disarmed worker=false start denied(NotReady)",
        "27s Ready worker=true start ok",
        "28s Locked(Missing) worker=false",
    ] {
        assert!(text.contains(line), "{text}");
    }
}
#[test]
fn rejects_empty_invalid_and_unknown_input() {
    for input in [
        "",
        "# empty\n",
        "0 20 21 22",
        "0 nan 21 22 -",
        "0 20 21 22 shell",
        "0 20 21 22 start extra",
    ] {
        assert!(!replay(input).status.success());
    }
}
