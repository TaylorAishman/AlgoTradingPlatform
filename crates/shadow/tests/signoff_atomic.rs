//! R-604: the sign-off report replaces the earlier one atomically and leaves
//! no temporary file behind.

use std::fs;

use pt_shadow::error::ShadowError;
use pt_shadow::signoff::{write_signoff, Criterion, SignoffReport, Verdict};

fn report(verdict: Verdict) -> SignoffReport {
    SignoffReport {
        verdict,
        criteria: vec![Criterion {
            id: "replay_mismatches",
            value: 0.0,
            limit: 0.0,
            pass: true,
        }],
        feed: "sip".to_string(),
    }
}

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn second_write_replaces_the_first_and_leaves_only_signoff_md() {
    // R-604
    let dir = tempfile::tempdir().expect("temp dir");
    write_signoff(&report(Verdict::Pass), dir.path()).expect("first write");
    let path = write_signoff(&report(Verdict::Fail), dir.path()).expect("second write");
    assert_eq!(names(dir.path()), ["signoff.md"]);
    let text = fs::read_to_string(path).expect("read");
    assert!(text.lines().any(|l| l == "Verdict: FAIL"), "{text}");
    assert!(!text.contains("Verdict: PASS"), "{text}");
}

#[cfg(unix)]
#[test]
fn second_write_replaces_the_file_instead_of_rewriting_it_in_place() {
    // R-604: a rename swaps in a new file, so a hard link to the first report
    // keeps the first content; an in-place rewrite would change it too.
    let dir = tempfile::tempdir().expect("temp dir");
    let out = dir.path().join("out");
    fs::create_dir(&out).expect("out dir");
    let first = write_signoff(&report(Verdict::Pass), &out).expect("first write");
    let link = dir.path().join("first.md");
    fs::hard_link(&first, &link).expect("hard link");
    write_signoff(&report(Verdict::Fail), &out).expect("second write");
    let kept = fs::read_to_string(&link).expect("read link");
    assert!(kept.lines().any(|l| l == "Verdict: PASS"), "{kept}");
    let text = fs::read_to_string(&first).expect("read report");
    assert!(text.lines().any(|l| l == "Verdict: FAIL"), "{text}");
}

#[test]
fn missing_directory_is_an_io_error() {
    // R-604 edge case: a directory that does not exist
    let dir = tempfile::tempdir().expect("temp dir");
    let missing = dir.path().join("absent");
    let err = write_signoff(&report(Verdict::Pass), &missing).unwrap_err();
    assert!(matches!(err, ShadowError::Io(_)), "{err:?}");
    assert!(!missing.exists());
}

#[test]
fn failed_replacement_leaves_no_temporary_file() {
    // R-604 edge case: a failed rename removes the temporary file
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir(dir.path().join("signoff.md")).expect("blocking directory");
    let err = write_signoff(&report(Verdict::Pass), dir.path()).unwrap_err();
    assert!(matches!(err, ShadowError::Io(_)), "{err:?}");
    assert_eq!(names(dir.path()), ["signoff.md"]);
}
