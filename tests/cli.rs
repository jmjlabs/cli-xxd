use assert_cmd::Command;

#[test]
fn dumps_and_reverts_plain_hex_via_stdin() {
    Command::cargo_bin("cli-xxd")
        .unwrap()
        .arg("-p")
        .write_stdin("ABC")
        .assert()
        .success()
        .stdout("414243\n");

    Command::cargo_bin("cli-xxd")
        .unwrap()
        .args(["-r", "-p"])
        .write_stdin("414243\n")
        .assert()
        .success()
        .stdout("ABC");
}
