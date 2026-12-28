use std::fs;
use std::path::PathBuf;

use mero_archive::{
    create, extract, info, list, ArchiveFormat, CreateFormat, CreateOptions, ExtractOptions,
};

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mero-packer-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn sample_tree(root: &std::path::Path) -> PathBuf {
    let folder = root.join("report");
    fs::create_dir_all(folder.join("inner")).unwrap();
    fs::write(folder.join("readme.txt"), b"hello from mero packer").unwrap();
    fs::write(folder.join("inner").join("data.bin"), vec![7u8; 4096]).unwrap();
    folder
}

fn assert_extracted(dest: &std::path::Path) {
    let readme = dest.join("report").join("readme.txt");
    assert!(readme.is_file(), "readme missing at {readme:?}");
    assert_eq!(fs::read(&readme).unwrap(), b"hello from mero packer");
    let data = dest.join("report").join("inner").join("data.bin");
    assert_eq!(fs::read(&data).unwrap().len(), 4096);
}

#[test]
fn zip_roundtrip() {
    let root = scratch("zip");
    let folder = sample_tree(&root);
    let archive = root.join("out.zip");

    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format: CreateFormat::Zip,
            level: 5,
            password: None,
        },
    )
    .unwrap();

    let listed = info(&archive, None).unwrap();
    assert_eq!(listed.format, ArchiveFormat::Zip);
    assert!(listed.file_count >= 2, "expected files, got {:?}", listed);

    let dest = root.join("out");
    extract(&archive, &dest, &ExtractOptions::default()).unwrap();
    assert_extracted(&dest);
}

#[test]
fn sevenz_roundtrip() {
    let root = scratch("sevenz");
    let folder = sample_tree(&root);
    let archive = root.join("out.7z");

    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format: CreateFormat::SevenZ,
            level: 5,
            password: None,
        },
    )
    .unwrap();

    let listed = list(&archive, None).unwrap();
    assert!(listed.iter().any(|e| e.path.ends_with("readme.txt")));

    let dest = root.join("out");
    extract(&archive, &dest, &ExtractOptions::default()).unwrap();
    assert_extracted(&dest);
}

#[test]
fn tar_gz_roundtrip() {
    let root = scratch("targz");
    let folder = sample_tree(&root);
    let archive = root.join("out.tar.gz");

    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format: CreateFormat::TarGz,
            level: 5,
            password: None,
        },
    )
    .unwrap();

    let listed = info(&archive, None).unwrap();
    assert_eq!(listed.format, ArchiveFormat::TarGz);

    let dest = root.join("out");
    extract(&archive, &dest, &ExtractOptions::default()).unwrap();
    assert_extracted(&dest);
}

#[test]
fn zip_password_roundtrip() {
    let root = scratch("zippw");
    let folder = sample_tree(&root);
    let archive = root.join("locked.zip");

    create(
        &archive,
        std::slice::from_ref(&folder),
        &CreateOptions {
            format: CreateFormat::Zip,
            level: 5,
            password: Some("mero".to_string()),
        },
    )
    .unwrap();

    let dest = root.join("out");
    let options = ExtractOptions {
        password: Some("mero".to_string()),
        only: Vec::new(),
    };
    extract(&archive, &dest, &options).unwrap();
    assert_extracted(&dest);
}
