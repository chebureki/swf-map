use std::{fs, path::Path, process::Command};

use sha2::{Digest, Sha256};

#[test]
fn creates_symlink_tree_from_mapping_dir() {
    let temp = tempfile::tempdir().unwrap();
    let archive_file = temp.path().join("archive/messy/BoilerRoom.swf");
    let mapping_file = temp.path().join("mapping/media/room/1.swf");
    let target_dir = temp.path().join("out");

    write_file(&archive_file, b"hello media\n");
    write_file(&mapping_file, hex_sha256(b"hello media\n").as_bytes());

    let output = Command::new(env!("CARGO_BIN_EXE_box-node-media"))
        .arg("--archive")
        .arg(temp.path().join("archive"))
        .arg("--target")
        .arg(&target_dir)
        .arg("--mapping")
        .arg(temp.path().join("mapping"))
        .output()
        .unwrap();

    assert_success(output);

    let output_file = target_dir.join("media/room/1.swf");
    assert_eq!(fs::read(&output_file).unwrap(), b"hello media\n");
    assert_eq!(
        fs::read_link(output_file).unwrap(),
        archive_file.canonicalize().unwrap()
    );
}

#[test]
fn fails_when_target_exists() {
    let temp = tempfile::tempdir().unwrap();
    let archive_file = temp.path().join("archive/file.swf");
    let mapping_file = temp.path().join("mapping/file.swf");
    let target_dir = temp.path().join("out");

    write_file(&archive_file, b"content");
    write_file(&mapping_file, hex_sha256(b"content").as_bytes());
    fs::create_dir_all(&target_dir).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_box-node-media"))
        .arg("--archive")
        .arg(temp.path().join("archive"))
        .arg("--target")
        .arg(&target_dir)
        .arg("--mapping")
        .arg(temp.path().join("mapping"))
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("target directory already exists"));
}

#[test]
fn later_mapping_overwrites_earlier_mapping() {
    let temp = tempfile::tempdir().unwrap();
    let old_archive_file = temp.path().join("archive/old.swf");
    let new_archive_file = temp.path().join("archive/new.swf");
    let old_mapping_file = temp.path().join("mapping-old/media/room/1.swf");
    let new_mapping_file = temp.path().join("mapping-new/media/room/1.swf");
    let target_dir = temp.path().join("out");

    write_file(&old_archive_file, b"old");
    write_file(&new_archive_file, b"new");
    write_file(&old_mapping_file, hex_sha256(b"old").as_bytes());
    write_file(&new_mapping_file, hex_sha256(b"new").as_bytes());

    let output = Command::new(env!("CARGO_BIN_EXE_box-node-media"))
        .arg("--archive")
        .arg(temp.path().join("archive"))
        .arg("--target")
        .arg(&target_dir)
        .arg("--mapping")
        .arg(temp.path().join("mapping-old"))
        .arg("--mapping")
        .arg(temp.path().join("mapping-new"))
        .output()
        .unwrap();

    assert_success(output);

    let output_file = target_dir.join("media/room/1.swf");
    assert_eq!(fs::read(&output_file).unwrap(), b"new");
    assert_eq!(
        fs::read_link(output_file).unwrap(),
        new_archive_file.canonicalize().unwrap()
    );
}

fn write_file(path: &Path, contents: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn hex_sha256(contents: &[u8]) -> String {
    let hash = Sha256::digest(contents);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn assert_success(output: std::process::Output) {
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
