// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_help_exits_cleanly() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-betteroffice");

    // Act
    let out = Command::new(bin).arg("--help").output().expect("spawn");

    // Assert
    assert!(out.status.success() || out.status.code() == Some(2));
}
