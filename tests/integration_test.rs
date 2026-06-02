use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn test_filter_with_sample_files() {
    let output_file = PathBuf::from("test_output_temp.txt");

    // Run the CLI
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "test_input.txt",
            "test_prefixes.txt",
            "30",
            output_file.to_str().unwrap(),
        ])
        .current_dir(".")
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Verify output file exists and has expected content
    let result = fs::read_to_string(&output_file).expect("Failed to read output file");

    // Expected lines (those that weren't filtered out)
    assert!(result.contains("This is a normal line"));
    assert!(result.contains("This is another short line"));
    assert!(result.contains("INFO: This is informational"));
    assert!(result.contains("WARNING: This short one stays"));
    assert!(result.contains("ERROR: Short"));

    // Lines that should NOT be in output (filtered out)
    // The long ERROR line should be removed
    assert!(!result.contains("ERROR: A very very very very very very long error message"));

    // Cleanup
    fs::remove_file(&output_file).ok();
}
