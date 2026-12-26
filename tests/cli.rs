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

#[test]
fn export_pwa_writes_zero_cdn_offline_bundle_aaa() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-betteroffice");
    let out_dir =
        std::env::temp_dir().join(format!("sigmaos-betteroffice-pwa-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);

    // Act
    let res = Command::new(bin)
        .args(["export-pwa", "--out", out_dir.to_str().unwrap(), "--json"])
        .output()
        .expect("spawn export-pwa");
    let html = std::fs::read_to_string(out_dir.join("index.html")).unwrap_or_default();
    let manifest_ok = out_dir.join("manifest.webmanifest").is_file();
    let sw_ok = out_dir.join("sw.js").is_file();
    let _ = std::fs::remove_dir_all(&out_dir);

    // Assert
    assert!(res.status.success());
    assert!(manifest_ok);
    assert!(sw_ok);
    assert!(html.contains("SigmaOS BetterOffice"));
    assert!(!html.contains("https://"));
    assert!(!html.contains("src=\"http"));
    assert!(!html.contains("href=\"http"));
}
