// SPDX-License-Identifier: MIT

use super::*;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/rar")
        .join(name)
}

fn run(
    archive: &Path,
    destination: &Path,
    password: Option<&str>,
) -> Result<ArchiveOutcome<Option<String>>, ArchiveError> {
    extract(Request {
        archive,
        destination,
        name: archive.file_name().unwrap().to_str().unwrap(),
        password,
        progress: &AtomicUsize::new(0),
        total: &AtomicUsize::new(0),
        cancelled: &AtomicBool::new(false),
    })
}

#[test]
fn sevenzip_multipart_rar_extracts_into_named_folder_and_keeps_existing_folder() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    fs::create_dir(output.join("sample")).unwrap();
    fs::write(output.join("sample/keep"), b"original").unwrap();
    let archive = fixture("multipart/sample.part2.rar");
    let result = run(&archive, &output, None).unwrap();
    assert!(matches!(result, ArchiveOutcome::Completed(Some(name)) if name == "sample (1)"));
    let bytes = fs::read(output.join("sample (1)/LibarchiveAddingTest.html")).unwrap();
    assert_eq!(
        hex::encode(Sha256::digest(bytes)),
        "ee16390e87152d7dec632ae2b37566da6135966e46b5166e6f40a1c827fa61ad"
    );
    assert_eq!(fs::read(output.join("sample/keep")).unwrap(), b"original");
    assert!(!output.join("LibarchiveAddingTest.html").exists());
}

#[test]
fn sevenzip_missing_volume_is_an_error_and_never_reports_completion() {
    let root = tempfile::tempdir().unwrap();
    let archive = root.path().join("missing.part.1.rar");
    fs::copy(fixture("multipart/sample.part1.rar"), &archive).unwrap();
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    assert!(matches!(
        run(&archive, &output, None),
        Err(ArchiveError::Failed(message)) if message.contains("Missing volume")
    ));
    assert!(!output.join("LibarchiveAddingTest.html").exists());
}

#[test]
fn sevenzip_password_retry_removes_partial_files_and_success_stays_in_folder() {
    let root = tempfile::tempdir().unwrap();
    let archive = fixture("encrypted.rar");
    assert!(matches!(
        run(&archive, root.path(), None),
        Err(ArchiveError::PasswordRequired(_))
    ));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    assert!(matches!(
        run(&archive, root.path(), Some("wrong")),
        Err(ArchiveError::IncorrectPassword(_))
    ));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    assert!(
        matches!(run(&archive, root.path(), Some("unrar")), Ok(ArchiveOutcome::Completed(Some(name))) if name == "encrypted")
    );
    assert_eq!(
        fs::metadata(root.path().join("encrypted/.gitignore"))
            .unwrap()
            .len(),
        18
    );
}

#[test]
fn sevenzip_cancelled_before_start_does_not_leave_a_folder() {
    let root = tempfile::tempdir().unwrap();
    let archive = fixture("multipart/sample.part1.rar");
    let result = extract(Request {
        archive: &archive,
        destination: root.path(),
        name: "sample.part1.rar",
        password: None,
        progress: &AtomicUsize::new(0),
        total: &AtomicUsize::new(0),
        cancelled: &AtomicBool::new(true),
    });
    assert_eq!(result.unwrap_err(), ArchiveError::Cancelled);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}
