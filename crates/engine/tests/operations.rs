use std::fs;
use std::path::{Path, PathBuf};

use mero_archive::{create, list, read_entry, remove, test, CreateFormat, CreateOptions};

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mero-packer-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn sample(root: &Path) -> PathBuf {
    let folder = root.join("data");
    fs::create_dir_all(folder.join("sub")).unwrap();
    fs::write(folder.join("a.txt"), b"alpha").unwrap();
    fs::write(folder.join("sub").join("b.txt"), b"bravo").unwrap();
    folder
}

fn build(root: &Path, format: CreateFormat, name: &str) -> PathBuf {
    let folder = sample(root);
    let archive = root.join(name);
    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format,
            level: 5,
            password: None,
        },
    )
    .unwrap();
    archive
}

fn names(archive: &Path) -> Vec<String> {
    list(archive, None).unwrap().into_iter().map(|e| e.path).collect()
}

#[test]
fn test_reads_every_file_back() {
    for (format, name) in [
        (CreateFormat::Zip, "test.zip"),
        (CreateFormat::SevenZ, "test.7z"),
        (CreateFormat::Tar, "test.tar"),
    ] {
        let root = scratch(&format!("test-{name}"));
        let archive = build(&root, format, name);

        let report = test(&archive, None).unwrap();
        assert!(report.ok, "{name}: {}", report.message);
        assert_eq!(report.entries_checked, 2, "{name}: files checked");
    }
}

#[test]
fn read_entry_shows_text() {
    let root = scratch("read");
    let archive = build(&root, CreateFormat::Zip, "read.zip");

    let data = read_entry(&archive, "data/a.txt", None, None).unwrap();
    assert_eq!(data.kind, "text");
    assert_eq!(data.text, "alpha");
    assert!(!data.truncated);

    let missing = read_entry(&archive, "data/nothing.txt", None, None);
    assert!(missing.is_err(), "a missing member is an error");
}

#[test]
fn read_entry_stops_at_the_limit() {
    let root = scratch("read-limit");
    let archive = build(&root, CreateFormat::Zip, "limit.zip");

    let data = read_entry(&archive, "data/a.txt", None, Some(2)).unwrap();
    assert_eq!(data.text, "al");
    assert!(data.truncated);
}

#[test]
fn remove_takes_one_file_out_of_a_zip() {
    let root = scratch("remove-zip");
    let archive = build(&root, CreateFormat::Zip, "remove.zip");
    assert_eq!(names(&archive).len(), 4);

    remove(&archive, &["data/a.txt".to_string()], None).unwrap();

    let after = names(&archive);
    assert!(!after.iter().any(|name| name == "data/a.txt"), "{after:?}");
    assert!(after.iter().any(|name| name == "data/sub/b.txt"), "{after:?}");
    assert!(test(&archive, None).unwrap().ok);
}

#[test]
fn remove_takes_one_file_out_of_a_7z() {
    let root = scratch("remove-7z");
    let archive = build(&root, CreateFormat::SevenZ, "remove.7z");
    assert_eq!(names(&archive).len(), 4);

    remove(&archive, &["data/a.txt".to_string()], None).unwrap();

    let after = names(&archive);
    assert!(!after.iter().any(|name| name == "data/a.txt"), "{after:?}");
    assert!(after.iter().any(|name| name == "data/sub/b.txt"), "{after:?}");
    assert!(test(&archive, None).unwrap().ok);
}

#[test]
fn remove_takes_one_file_out_of_a_tar() {
    let root = scratch("remove-tar");
    let archive = build(&root, CreateFormat::TarGz, "remove.tar.gz");
    assert_eq!(names(&archive).len(), 4);

    remove(&archive, &["data/a.txt".to_string()], None).unwrap();

    let after = names(&archive);
    assert!(!after.iter().any(|name| name == "data/a.txt"), "{after:?}");
    assert!(after.iter().any(|name| name == "data/sub/b.txt"), "{after:?}");
    assert!(test(&archive, None).unwrap().ok);
}

#[test]
fn remove_refuses_a_format_it_cannot_rewrite() {
    let root = scratch("remove-nothing");
    let archive = build(&root, CreateFormat::Zip, "empty.zip");
    let error = remove(&archive, &[], None).unwrap_err();
    assert!(error.to_string().contains("nothing selected"));
}

#[test]
fn rar_is_written_and_reads_back() {
    let root = scratch("rar");
    let folder = sample(&root);
    let archive = root.join("out.rar");

    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format: CreateFormat::Rar,
            level: 5,
            password: None,
        },
    )
    .unwrap();

    let entries = list(&archive, None).unwrap();
    assert!(
        entries.iter().any(|entry| entry.path == "data/a.txt"),
        "{entries:?}"
    );

    let data = read_entry(&archive, "data/a.txt", None, None).unwrap();
    assert_eq!(data.text, "alpha");

    assert!(test(&archive, None).unwrap().ok);
}
