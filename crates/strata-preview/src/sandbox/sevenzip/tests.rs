// SPDX-License-Identifier: MIT

use super::*;

#[test]
fn sevenzip_percent_tracks_split_tokens_and_never_finishes_before_publication() {
    let progress = AtomicUsize::new(0);
    let mut parser = Percent::default();
    for chunk in [b"  1".as_slice(), b"2%\x08\x08", b" 51", b"%", b"100%"] {
        parser.feed(chunk, &progress);
    }
    assert_eq!(progress.load(Ordering::Relaxed), 99);
    parser.feed(b"10%", &progress);
    assert_eq!(progress.load(Ordering::Relaxed), 99);
}

#[test]
fn sevenzip_volume_group_excludes_unrelated_archives_and_starts_at_part_one() {
    let root = tempfile::tempdir().expect("fixture");
    for style in ["part", "part."] {
        for number in [1, 2, 3] {
            fs::write(
                root.path().join(format!("sample.{style}{number}.rar")),
                b"fixture",
            )
            .expect("part");
        }
        let selected = root.path().join(format!("sample.{style}2.rar"));
        let (first, members) = volumes(&selected).expect("volumes");
        assert_eq!(first, root.path().join(format!("sample.{style}1.rar")));
        assert_eq!(members.len(), 3);
    }
}

#[test]
fn sevenzip_cancellation_stops_an_active_decoder() {
    use std::process::Command;
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("large.bin");
    fs::File::create(&source)
        .unwrap()
        .set_len(128 * 1024 * 1024)
        .unwrap();
    let archive = root.path().join("large.zip");
    assert!(
        Command::new("7z")
            .args(["a", "-mx=0"])
            .arg(&archive)
            .arg(&source)
            .stdout(Stdio::null())
            .status()
            .unwrap()
            .success()
    );
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    let cancelled = AtomicBool::new(false);
    let progress = AtomicUsize::new(0);
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            extract(Request {
                archive: &archive,
                output: &output,
                password: None,
                progress: &progress,
                cancelled: &cancelled,
            })
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while fs::read_dir(&output).unwrap().next().is_none()
            && std::time::Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(1));
        }
        cancelled.store(true, Ordering::Relaxed);
        assert!(matches!(worker.join().unwrap(), Err(Failure::Cancelled)));
    });
}

#[test]
fn sevenzip_hostile_member_paths_cannot_write_beside_the_destination() {
    let root = tempfile::tempdir().unwrap();
    let archive = root.path().join("archive;touch injected.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
    zip.start_file("../../outside", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"hostile").unwrap();
    zip.finish().unwrap();
    let outside = root.path().join("outside");
    fs::write(&outside, b"original").unwrap();
    let output = root.path().join("output");
    fs::create_dir(&output).unwrap();
    extract(Request {
        archive: &archive,
        output: &output,
        password: None,
        progress: &AtomicUsize::new(0),
        cancelled: &AtomicBool::new(false),
    })
    .expect("the decoder must actually extract the sanitized member");
    assert_eq!(fs::read(output.join("outside")).unwrap(), b"hostile");
    assert_eq!(fs::read(&outside).unwrap(), b"original");
    assert!(!root.path().join("injected.zip").exists());
}
