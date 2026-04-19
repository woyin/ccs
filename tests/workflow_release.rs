use std::fs;

#[test]
fn release_workflow_targets_four_platform_archives() {
    let workflow = fs::read_to_string(".github/workflows/release.yml").unwrap();

    assert!(workflow.contains("darwin-aarch64"));
    assert!(workflow.contains("darwin-x86_64"));
    assert!(workflow.contains("linux-aarch64"));
    assert!(workflow.contains("linux-x86_64"));
    assert!(workflow.contains("actions/upload-artifact@v4"));
    assert!(workflow.contains("actions/download-artifact@v4"));
}
