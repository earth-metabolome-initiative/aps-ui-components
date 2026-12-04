//! `cargo xtask mobile` over pages that pass and fail each check, on each
//! platform. The drivers and browsers `xtask/src/mobile.rs` names must be
//! installed, and on Linux the tests run under
//! `dbus-run-session -- xvfb-run --auto-servernum`.

use std::{path::Path, process::Command};

/// Whether `cargo xtask mobile <platform>` passes the page `page` of
/// `tests/pages`, and everything it printed.
fn judge(platform: &str, page: &str) -> (bool, String) {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pages").join(page);
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["mobile", platform, &format!("file://{}", page.display())])
        .output()
        .expect("the xtask runs");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.success(), printed)
}

/// Asserts that `platform` fails `page` with a `check` failure.
fn fails(platform: &str, page: &str, check: &str) {
    let (passed, printed) = judge(platform, page);
    assert!(!passed, "{printed}");
    assert!(printed.contains(&format!("{check}: ")), "{printed}");
}

/// Asserts that `platform` passes `page` at the 414 by 896 viewport.
fn passes(platform: &str, page: &str) {
    let (passed, printed) = judge(platform, page);
    assert!(passed, "{printed}");
    assert!(printed.contains(&format!("{platform} at 414x896")), "{printed}");
}

#[test]
fn android_passes_targets_of_48px_and_fails_smaller_ones() {
    passes("android", "large.html");
    fails("android", "between.html", "tap target");
    fails("android", "small.html", "tap target");
}

#[test]
fn ios_passes_targets_of_44px_and_more_and_fails_smaller_ones() {
    passes("ios", "large.html");
    passes("ios", "between.html");
    fails("ios", "small.html", "tap target");
}

#[test]
fn content_wider_than_the_phone_fails_on_both_platforms() {
    fails("android", "overflow.html", "overflow");
    fails("ios", "overflow.html", "overflow");
}

#[test]
fn android_fails_a_page_that_declares_no_viewport() {
    let (passed, printed) = judge("android", "no-viewport.html");
    assert!(!passed, "{printed}");
    assert!(printed.contains("rather than 414x896"), "{printed}");
}
