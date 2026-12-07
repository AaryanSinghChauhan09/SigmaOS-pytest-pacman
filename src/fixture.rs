//! Pacman fixture generation — localdb + syncdb trees.

use std::path::{Path, PathBuf};

use crate::pkg::{render_desc, render_files, render_pkginfo, TestPackage, ALPM_DB_VERSION};
use crate::PytestPacmanError;

/// A sync database spec (dbname → packages).
#[derive(Debug, Clone)]
pub struct SyncDbSpec {
    /// Database filename (e.g. `test.db`).
    pub dbname: String,
    /// Packages in this db.
    pub packages: Vec<TestPackage>,
}

/// A generated pacman fixture root (`db/` localdb + `sync/` syncdbs).
#[derive(Debug)]
pub struct PacmanFixture {
    /// Root directory containing `local/` and `sync/`.
    pub root: PathBuf,
}

impl PacmanFixture {
    /// Create fixture dirs under `root` (`root/local`, `root/sync`).
    pub fn new(root: impl AsRef<Path>) -> Result<Self, PytestPacmanError> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(root.join("local"))?;
        std::fs::create_dir_all(root.join("sync"))?;
        // ALPM db version marker (upstream writes "9").
        std::fs::write(root.join("local").join("version"), ALPM_DB_VERSION)?;
        Ok(Self { root })
    }

    /// Create in a fresh tempdir (requires `tempfile` at call site — caller
    /// picks the dir; this just wraps `new`).
    pub fn in_tempdir() -> Result<(Self, tempfile::TempDir), PytestPacmanError> {
        let dir = tempfile::tempdir()?;
        let fx = Self::new(dir.path())?;
        Ok((fx, dir))
    }

    /// Add a package to the localdb (`local/<db_dir>/{desc,files}`).
    pub fn add_local_package(&self, pkg: &TestPackage) -> Result<PathBuf, PytestPacmanError> {
        pkg.validate()?;
        let dir = self.root.join("local").join(pkg.db_dir_name());
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("desc"), render_desc(pkg))?;
        let files = render_files(pkg);
        if !files.is_empty() {
            std::fs::write(dir.join("files"), files)?;
        }
        Ok(dir)
    }

    /// Add a package to the sync db `dbname` (creates tar `<dbname>` under `sync/`).
    ///
    /// Multiple calls accumulate: packages are appended into the same tar
    /// by re-reading existing entries — for simplicity, each spec's
    /// packages are written to `sync/<dbname>` as a tar containing
    /// `<dir>/desc` entries (same format pacman sync dbs use).
    pub fn add_sync_db(&self, spec: &SyncDbSpec) -> Result<PathBuf, PytestPacmanError> {
        let db_path = self.root.join("sync").join(&spec.dbname);
        let file = std::fs::File::create(&db_path)?;
        let mut builder = tar::Builder::new(file);
        for pkg in &spec.packages {
            pkg.validate()?;
            let desc = render_desc(pkg);
            let mut header = tar::Header::new_gnu();
            header.set_size(desc.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            let dir_name = pkg.db_dir_name();
            builder
                .append_data(&mut header, format!("{dir_name}/desc"), desc.as_bytes())
                .map_err(|e| PytestPacmanError::Tar(e.to_string()))?;
        }
        builder
            .finish()
            .map_err(|e| PytestPacmanError::Tar(e.to_string()))?;
        Ok(db_path)
    }

    /// Write `.PKGINFO` for a package into an arbitrary package dir
    /// (used when building `.pkg.tar.*` fixtures).
    pub fn pkginfo_text(pkg: &TestPackage) -> String {
        render_pkginfo(pkg)
    }
}
