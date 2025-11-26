use std::process::Command;
use std::str;

#[test]
fn test_spec_example_csv_roundtrip() {
    let output = Command::new("cargo")
        .args(&["run", "--", "data/test_spec_example.csv"])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed: {}",
        str::from_utf8(&output.stderr).unwrap()
    );

    let stdout = str::from_utf8(&output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    assert_eq!(lines[0], "client,available,held,total,locked");
    assert!(lines.len() >= 2, "Expected at least header and one account");

    let mut found_client_1 = false;
    let mut found_client_2 = false;

    for line in lines.iter().skip(1) {
        if line.starts_with("1,") {
            found_client_1 = true;
            assert!(
                line.contains("1.5000"),
                "Client 1 should have 1.5000 available"
            );
            assert!(line.contains("false"), "Client 1 should not be locked");
        } else if line.starts_with("2,") {
            found_client_2 = true;
            assert!(
                line.contains("2.0000"),
                "Client 2 should have 2.0000 available"
            );
            assert!(line.contains("false"), "Client 2 should not be locked");
        }
    }

    assert!(found_client_1, "Client 1 not found in output");
    assert!(found_client_2, "Client 2 not found in output");
}

#[test]
fn test_fraud_scenario_csv_roundtrip() {
    let output = Command::new("cargo")
        .args(&["run", "--", "data/test_fraud.csv"])
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Command failed: {}",
        str::from_utf8(&output.stderr).unwrap()
    );

    let stdout = str::from_utf8(&output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    assert_eq!(lines[0], "client,available,held,total,locked");

    let client_1_line = lines
        .iter()
        .find(|line| line.starts_with("1,"))
        .expect("Client 1 not found in output");

    assert!(
        client_1_line.contains("-10.0000"),
        "Client 1 should have -10.0000 available after chargeback"
    );
    assert!(
        client_1_line.contains("0.0000"),
        "Client 1 should have 0.0000 held after chargeback"
    );
    assert!(
        client_1_line.contains("true"),
        "Client 1 should be locked after chargeback"
    );
}

#[test]
fn test_csv_formatting() {
    let output = Command::new("cargo")
        .args(&["run", "--", "data/test_complex.csv"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    let stdout = str::from_utf8(&output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();

    assert_eq!(lines[0], "client,available,held,total,locked");

    for (i, line) in lines.iter().enumerate().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        assert_eq!(
            fields.len(),
            5,
            "Line {} should have 5 fields: {}",
            i + 1,
            line
        );

        fields[0]
            .parse::<u16>()
            .expect(&format!("Client ID should be u16: {}", fields[0]));

        assert!(
            fields[4] == "true" || fields[4] == "false",
            "Locked should be true/false: {}",
            fields[4]
        );
    }
}

#[test]
fn test_decimal_precision() {
    let output = Command::new("cargo")
        .args(&["run", "--", "data/test_complex.csv"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    let stdout = str::from_utf8(&output.stdout).unwrap();
    assert!(
        stdout.contains("4.0001"),
        "Should preserve 4 decimal places"
    );
}
