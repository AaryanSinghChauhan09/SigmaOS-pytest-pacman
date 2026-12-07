//! Package spec model + desc/files/pkginfo renderers.
//!
//! Mirrors upstream `package.json`/`core.json` test fixtures and the
//! `_generate_pkginfo`/`_generate_desc`/`_generate_files` functions.

use serde::Deserialize;
use serde_json::Value;

use crate::PytestPacmanError;

/// ALPM database format version written to `alpm/dbversion` upstream.
pub const ALPM_DB_VERSION: &str = "9";

/// A test package specification (subset of upstream JSON fixture fields).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TestPackage {
    /// Package name.
    pub pkgname: String,
    /// Package base.
    #[serde(default)]
    pub pkgbase: String,
    /// Version (pkgver or full `epoch:pkgver-pkgrel`).
    #[serde(default)]
    pub pkgver: String,
    /// Package release.
    #[serde(default)]
    pub pkgrel: String,
    /// Description.
    #[serde(default)]
    pub pkgdesc: String,
    /// URL.
    #[serde(default)]
    pub url: String,
    /// Build date (unix).
    #[serde(default)]
    pub builddate: i64,
    /// Packager.
    #[serde(default)]
    pub packager: String,
    /// Architecture.
    #[serde(default)]
    pub arch: String,
    /// Size fields.
    #[serde(default)]
    pub size: i64,
    /// Installed size.
    #[serde(default)]
    pub isize: i64,
    /// License list.
    #[serde(default, deserialize_with = "de_list")]
    pub license: Vec<String>,
    /// Dependency lists.
    #[serde(default, deserialize_with = "de_list")]
    pub depend: Vec<String>,
    /// Optional dependencies.
    #[serde(default, deserialize_with = "de_list")]
    pub optdepend: Vec<String>,
    /// Build dependencies.
    #[serde(default, deserialize_with = "de_list")]
    pub makedepend: Vec<String>,
    /// Check dependencies.
    #[serde(default, deserialize_with = "de_list")]
    pub checkdepend: Vec<String>,
    /// Conflicting packages.
    #[serde(default, deserialize_with = "de_list")]
    pub conflict: Vec<String>,
    /// Provided virtual packages.
    #[serde(default, deserialize_with = "de_list")]
    pub provides: Vec<String>,
    /// Replaced packages.
    #[serde(default, deserialize_with = "de_list")]
    pub replaces: Vec<String>,
    /// Package groups.
    #[serde(default, deserialize_with = "de_list")]
    pub group: Vec<String>,
    /// Backup file list.
    #[serde(default, deserialize_with = "de_list")]
    pub backup: Vec<String>,
    /// Installed files list.
    #[serde(default, deserialize_with = "de_list")]
    pub files: Vec<String>,
}

/// Accept either a string or array of strings for list fields.
fn de_list<'de, D>(d: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Value::deserialize(d)?;
    Ok(match v {
        Value::String(s) => vec![s],
        Value::Array(a) => a
            .into_iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => vec![],
    })
}

impl TestPackage {
    /// Parse a package spec from JSON text.
    pub fn from_json(text: &str) -> Result<Self, PytestPacmanError> {
        Ok(serde_json::from_str(text)?)
    }

    /// Validate required fields for a usable package spec.
    pub fn validate(&self) -> Result<(), PytestPacmanError> {
        if self.pkgname.is_empty() {
            return Err(PytestPacmanError::MissingField("pkgname"));
        }
        if self.pkgver.is_empty() {
            return Err(PytestPacmanError::MissingField("pkgver"));
        }
        Ok(())
    }

    /// `epoch:pkgver-pkgrel` or `pkgver-pkgrel` version string.
    pub fn full_version(&self) -> String {
        if self.pkgrel.is_empty() {
            return self.pkgver.clone();
        }
        if self.pkgver.contains(':') || self.pkgver.contains('-') {
            // Already full.
            return self.pkgver.clone();
        }
        format!("{}-{}", self.pkgver, self.pkgrel)
    }

    /// Localdb directory name: `<pkgname>-<full_version>-<arch>`.
    pub fn db_dir_name(&self) -> String {
        let arch = if self.arch.is_empty() {
            "x86_64"
        } else {
            &self.arch
        };
        format!("{}-{}-{}", self.pkgname, self.full_version(), arch)
    }
}

/// Render a localdb `desc` file (`%FIELD%` format, like upstream).
///
/// Skips `backup`/`files` keys, uppercases field names, blank line after
/// each value.
pub fn render_desc(pkg: &TestPackage) -> String {
    let mut desc = String::new();
    let mut field = |name: &str, values: &[String]| {
        if values.is_empty() {
            return;
        }
        desc.push_str(&format!("%{}%\n", name.to_uppercase()));
        for v in values {
            desc.push_str(v);
            desc.push_str("\n\n");
        }
    };
    let one = |v: &str| -> Vec<String> {
        if v.is_empty() {
            vec![]
        } else {
            vec![v.to_string()]
        }
    };
    field("NAME", &one(&pkg.pkgname));
    if !pkg.pkgbase.is_empty() {
        field("BASE", &one(&pkg.pkgbase));
    }
    field("VERSION", &one(&pkg.full_version()));
    field("DESC", &one(&pkg.pkgdesc));
    field("URL", &one(&pkg.url));
    field("BUILDDATE", &[pkg.builddate.to_string()]);
    field("PACKAGER", &one(&pkg.packager));
    field(
        "ARCH",
        &one(if pkg.arch.is_empty() {
            "x86_64"
        } else {
            &pkg.arch
        }),
    );
    field("SIZE", &[pkg.size.to_string()]);
    field("ISIZE", &[pkg.isize.to_string()]);
    field("LICENSE", &pkg.license);
    field("REPLACES", &pkg.replaces);
    field("GROUP", &pkg.group);
    field("DEPENDS", &pkg.depend);
    field("OPTDEPENDS", &pkg.optdepend);
    field("CONFLICTS", &pkg.conflict);
    field("PROVIDES", &pkg.provides);
    desc
}

/// Render a localdb `files` file (`%FILES%` + `%BACKUP%` sections).
pub fn render_files(pkg: &TestPackage) -> String {
    let mut out = String::new();
    if !pkg.files.is_empty() {
        out.push_str("%FILES%\n");
        for f in &pkg.files {
            out.push_str(f);
            out.push('\n');
        }
    }
    if !pkg.backup.is_empty() {
        out.push_str("\n%BACKUP%\n");
        for f in &pkg.backup {
            out.push_str(f);
            out.push('\n');
        }
    }
    out
}

/// Render `.PKGINFO` text (`key = value` lines).
pub fn render_pkginfo(pkg: &TestPackage) -> String {
    let mut out = String::new();
    let mut emit = |k: &str, vals: &[String]| {
        for v in vals {
            out.push_str(&format!("{k} = {v}\n"));
        }
    };
    let one = |v: &str| -> Vec<String> {
        if v.is_empty() {
            vec![]
        } else {
            vec![v.to_string()]
        }
    };
    emit("pkgname", &one(&pkg.pkgname));
    emit(
        "pkgbase",
        &one(if pkg.pkgbase.is_empty() {
            &pkg.pkgname
        } else {
            &pkg.pkgbase
        }),
    );
    emit("pkgver", &one(&pkg.pkgver));
    emit(
        "pkgrel",
        &one(if pkg.pkgrel.is_empty() {
            "1"
        } else {
            &pkg.pkgrel
        }),
    );
    emit("pkgdesc", &one(&pkg.pkgdesc));
    emit("url", &one(&pkg.url));
    emit("builddate", &[pkg.builddate.to_string()]);
    emit("packager", &one(&pkg.packager));
    emit("size", &[pkg.size.to_string()]);
    emit(
        "arch",
        &one(if pkg.arch.is_empty() {
            "x86_64"
        } else {
            &pkg.arch
        }),
    );
    emit("license", &pkg.license);
    emit("depend", &pkg.depend);
    emit("optdepend", &pkg.optdepend);
    emit("conflict", &pkg.conflict);
    emit("provides", &pkg.provides);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_upstream_fixture() {
        let json = r#"{
            "pkgname": "filesystem",
            "pkgbase": "filesystem",
            "pkgver": "1-1",
            "pkgdesc": "filesystem",
            "url": "https://mirror.sigmaos.org",
            "builddate": 1599085821,
            "packager": "Test <test@mirror.sigmaos.org>",
            "arch": "x86_64",
            "license": "GPL",
            "depend": ["iana-etc", "vi"]
        }"#;
        let pkg = TestPackage::from_json(json).unwrap();
        assert_eq!(pkg.pkgname, "filesystem");
        assert_eq!(pkg.depend, vec!["iana-etc", "vi"]);
        assert_eq!(pkg.license, vec!["GPL"]);
        pkg.validate().unwrap();
    }

    #[test]
    fn test_render_desc_fields() {
        let pkg = TestPackage {
            pkgname: "foo".into(),
            pkgbase: "foo".into(),
            pkgver: "1.0".into(),
            pkgrel: "1".into(),
            pkgdesc: "test".into(),
            license: vec!["MIT".into()],
            depend: vec!["bar>=1".into()],
            ..Default::default()
        };
        let desc = render_desc(&pkg);
        assert!(desc.contains("%NAME%\nfoo"));
        assert!(desc.contains("%VERSION%\n1.0-1"));
        assert!(desc.contains("%DEPENDS%\nbar>=1"));
        assert!(desc.contains("%LICENSE%\nMIT"));
    }

    #[test]
    fn test_render_files() {
        let pkg = TestPackage {
            files: vec!["/usr/bin/foo".into()],
            backup: vec!["/etc/foo.conf".into()],
            ..Default::default()
        };
        let f = render_files(&pkg);
        assert!(f.contains("%FILES%"));
        assert!(f.contains("%BACKUP%"));
        assert!(f.contains("/etc/foo.conf"));
    }
}
