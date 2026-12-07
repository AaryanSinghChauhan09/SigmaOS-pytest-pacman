//! Integration tests for sigmaos-pytest-pacman.

use pytest_pacman::{PacmanFixture, SyncDbSpec, TestPackage};

#[test]
fn test_fixture_creates_localdb() {
    let (fx, _dir) = PacmanFixture::in_tempdir().unwrap();
    let pkg = TestPackage::from_json(
        r#"{
        "pkgname": "filesystem", "pkgbase": "filesystem", "pkgver": "1-1",
        "pkgdesc": "filesystem", "url": "https://mirror.sigmaos.org",
        "builddate": 1599085821, "packager": "Test <t@a>", "arch": "x86_64",
        "license": "GPL", "depend": ["iana-etc", "vi"]
    }"#,
    )
    .unwrap();
    let dir = fx.add_local_package(&pkg).unwrap();
    assert!(dir.join("desc").exists());
    let desc = std::fs::read_to_string(dir.join("desc")).unwrap();
    assert!(desc.contains("%NAME%\nfilesystem"));
    assert!(desc.contains("%DEPENDS%\niana-etc"));
    assert_eq!(
        std::fs::read_to_string(fx.root.join("local/version")).unwrap(),
        "9"
    );
}

#[test]
fn test_fixture_creates_syncdb_tar() {
    let (fx, _dir) = PacmanFixture::in_tempdir().unwrap();
    let pkg =
        TestPackage::from_json(r#"{"pkgname":"foo","pkgver":"1.0","pkgrel":"1","arch":"x86_64"}"#)
            .unwrap();
    let db = fx
        .add_sync_db(&SyncDbSpec {
            dbname: "test.db".into(),
            packages: vec![pkg],
        })
        .unwrap();
    assert!(db.exists());
    // Read back as tar.
    let data = std::fs::read(&db).unwrap();
    let mut archive = tar::Archive::new(data.as_slice());
    let names: Vec<_> = archive
        .entries()
        .unwrap()
        .map(|e| e.unwrap().path().unwrap().to_path_buf())
        .collect();
    assert!(names
        .iter()
        .any(|p| p.to_string_lossy().contains("foo-1.0-1-x86_64/desc")));
}

#[test]
fn test_pkginfo_rendering() {
    let pkg = TestPackage::from_json(
        r#"{"pkgname":"x","pkgver":"2","pkgrel":"3","license":["MIT"],"depend":["a","b"]}"#,
    )
    .unwrap();
    let text = PacmanFixture::pkginfo_text(&pkg);
    assert!(text.contains("pkgname = x"));
    assert!(text.contains("pkgrel = 3"));
    assert!(text.contains("depend = a"));
}

#[test]
fn test_validate_missing_fields() {
    let pkg = TestPackage::from_json(r#"{"pkgname":"x"}"#).unwrap();
    assert!(pkg.validate().is_err());
}
