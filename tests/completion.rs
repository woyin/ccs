use assert_cmd::Command;

#[test]
fn generates_zsh_completion_with_expected_commands() {
    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.args(["completion", "zsh"]);
    let output = cmd.assert().success().get_output().stdout.clone();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("list"));
    assert!(text.contains("current"));
    assert!(text.contains("init"));
    assert!(text.contains("raw"));
    assert!(text.contains("np"));
}

#[test]
fn generates_bash_completion_with_expected_commands() {
    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.args(["completion", "bash"]);
    let output = cmd.assert().success().get_output().stdout.clone();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("list"));
    assert!(text.contains("current"));
    assert!(text.contains("init"));
    assert!(text.contains("raw"));
    assert!(text.contains("np"));
}

#[test]
fn generates_fish_completion_with_expected_commands() {
    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.args(["completion", "fish"]);
    let output = cmd.assert().success().get_output().stdout.clone();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("list"));
    assert!(text.contains("current"));
    assert!(text.contains("init"));
    assert!(text.contains("raw"));
    assert!(text.contains("np"));
}
