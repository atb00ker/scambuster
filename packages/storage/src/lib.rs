//! Keeps each report as one HTML page in a folder that only the server's user can read.
//!
//! A file is named after the time of its report, for example
//! `20261223T021442Z-<random id>.html`. The owner reads a report by opening the file, and deletes it
//! by deleting the file.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write as _};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use scambuster_core::{DomainError, DomainResult, Report, ReportStore};
use tokio::sync::Mutex;
use uuid::Uuid;

/// The most all reports may take together. Anyone can submit, so without it the disk could fill up.
const TOTAL_MAX: u64 = 1024 * 1024 * 1024;
const TIME_FORMAT: &str = "%Y%m%dT%H%M%SZ";
const EXTENSION: &str = "html";
/// The name of a file until all of it is on the disk.
const UNFINISHED: &str = "partial";

#[derive(Clone)]
pub struct FileStore {
    folder: PathBuf,
    total_max: u64,
    /// Held while the folder changes, so that two reports cannot pass the size check together.
    changing: Arc<Mutex<()>>,
}

impl FileStore {
    /// Creates `folder` when it is missing, and checks that files can be written to it.
    pub fn open(folder: impl Into<PathBuf>) -> io::Result<Self> {
        let folder = folder.into();
        let mut builder = DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&folder)?;

        let probe = folder.join(format!("{}.{UNFINISHED}", Uuid::new_v4()));
        create(&probe)?;
        fs::remove_file(&probe)?;
        Ok(Self {
            folder,
            total_max: TOTAL_MAX,
            changing: Arc::default(),
        })
    }

    /// Runs `work` on the folder, away from the threads that answer requests.
    async fn change<T: Send + 'static>(
        &self,
        failed: &'static str,
        work: impl FnOnce(&Path) -> io::Result<T> + Send + 'static,
    ) -> DomainResult<T> {
        let changing = Arc::clone(&self.changing).lock_owned().await;
        let folder = self.folder.clone();
        tokio::task::spawn_blocking(move || {
            // Held until the work ends, also when the request is gone by then.
            let _changing = changing;
            work(&folder)
        })
        .await
        .map_err(|error| DomainError::internal(failed, error))?
        .map_err(|error| DomainError::internal(failed, error))
    }
}

#[async_trait]
impl ReportStore for FileStore {
    async fn save(&self, report: &Report) -> DomainResult<()> {
        let page = report.html();
        let time = report.submitted_at.strftime(TIME_FORMAT);
        let name = format!("{time}-{}", Uuid::new_v4());
        let total_max = self.total_max;
        let stored = self
            .change("storage.save.failed", move |folder| {
                let size = u64::try_from(page.len()).unwrap_or(u64::MAX);
                if total(folder)?.saturating_add(size) > total_max {
                    return Ok(false);
                }
                write(folder, &name, page.as_bytes())?;
                Ok(true)
            })
            .await?;
        if stored {
            return Ok(());
        }
        Err(DomainError::business_rule(
            "Scambuster cannot take more reports right now. Open Get Help to tell the bank and the police.",
            "REPORTS_FULL",
        ))
    }

    async fn delete_before(&self, limit: Timestamp) -> DomainResult<usize> {
        self.change("storage.delete.failed", move |folder| {
            let mut deleted = 0;
            for entry in fs::read_dir(folder)? {
                let path = entry?.path();
                if submitted_at(&path).is_some_and(|time| time < limit)
                    && present(fs::remove_file(&path))?.is_some()
                {
                    deleted += 1;
                }
            }
            Ok(deleted)
        })
        .await
    }
}

fn create(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    options.open(path)
}

/// Writes under another name first, so that a file with its final name is always complete.
fn write(folder: &Path, name: &str, content: &[u8]) -> io::Result<()> {
    let unfinished = folder.join(format!("{name}.{UNFINISHED}"));
    let written = create(&unfinished).and_then(|mut file| {
        file.write_all(content)?;
        file.sync_all()
    });
    let stored =
        written.and_then(|()| fs::rename(&unfinished, folder.join(format!("{name}.{EXTENSION}"))));
    if stored.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&unfinished);
    }
    stored
}

fn total(folder: &Path) -> io::Result<u64> {
    fs::read_dir(folder)?.try_fold(0_u64, |total, entry| {
        let size = present(entry?.metadata())?.map_or(0, |metadata| metadata.len());
        Ok(total.saturating_add(size))
    })
}

/// `None` for a file the owner deleted since the folder was listed.
fn present<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The time in the name of a file this store wrote, and `None` for every other file.
fn submitted_at(path: &Path) -> Option<Timestamp> {
    let extension = path.extension()?.to_str()?;
    if extension != EXTENSION && extension != UNFINISHED {
        return None;
    }
    let (time, id) = path.file_stem()?.to_str()?.split_once('-')?;
    Uuid::parse_str(id).ok()?;
    let time = DateTime::strptime(TIME_FORMAT, time).ok()?;
    Offset::UTC.to_timestamp(time).ok()
}

#[cfg(test)]
mod tests {
    use scambuster_core::{Arrival, Draft};

    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("scambuster-{}", Uuid::new_v4())))
        }

        fn files(&self) -> Vec<PathBuf> {
            fs::read_dir(&self.0)
                .expect("a folder")
                .map(|entry| entry.expect("an entry").path())
                .collect()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn report(submitted_at: &str) -> Report {
        let now = submitted_at.parse().expect("a time");
        let draft = Draft {
            link: "https://examplebank-kyc.example/login".to_owned(),
            bank: "Example Bank".to_owned(),
            received_at: now,
            arrival: Arrival::Sms,
            note: None,
            screenshot: None,
        };
        Report::prepare(draft, now).expect("a report")
    }

    #[tokio::test]
    async fn keeps_a_report_that_only_the_owner_can_read() {
        let folder = Folder::new();
        let store = FileStore::open(&folder.0).expect("opens");
        let report = report("2026-12-23T02:14:42Z");
        store.save(&report).await.expect("saves");

        let files = folder.files();
        assert_eq!(files.len(), 1);
        let name = files[0].file_name().and_then(|name| name.to_str());
        assert!(
            name.is_some_and(
                |name| name.starts_with("20261223T021442Z-") && name.ends_with(".html")
            )
        );
        assert_eq!(fs::read_to_string(&files[0]).expect("text"), report.html());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = |path: &Path| fs::metadata(path).expect("a file").permissions().mode();
            assert_eq!(mode(&files[0]) & 0o777, 0o600);
            assert_eq!(mode(&folder.0) & 0o777, 0o700);
        }
    }

    #[tokio::test]
    async fn deletes_only_its_own_old_files() {
        let folder = Folder::new();
        let store = FileStore::open(&folder.0).expect("opens");
        for time in ["2026-09-01T00:00:00Z", "2026-12-23T00:00:00Z"] {
            store.save(&report(time)).await.expect("saves");
        }
        fs::write(folder.0.join("20200101T000000Z-notes.html"), "mine").expect("writes");

        let limit = "2026-10-01T00:00:00Z".parse().expect("a time");
        assert_eq!(store.delete_before(limit).await.expect("deletes"), 1);
        assert_eq!(folder.files().len(), 2);
        assert_eq!(store.delete_before(limit).await.expect("deletes"), 0);
    }

    #[test]
    fn a_file_the_owner_just_deleted_is_no_failure() {
        let missing = std::env::temp_dir().join(Uuid::new_v4().to_string());
        assert!(matches!(present(fs::remove_file(&missing)), Ok(None)));
        assert!(present(fs::read_dir(std::env::temp_dir().join("\0"))).is_err());
    }

    #[tokio::test]
    async fn refuses_a_report_when_the_folder_is_full() {
        let folder = Folder::new();
        let mut store = FileStore::open(&folder.0).expect("opens");
        store.total_max = 10;
        let error = store
            .save(&report("2026-12-23T00:00:00Z"))
            .await
            .expect_err("full");
        assert_eq!(error.code(), "REPORTS_FULL");
        assert!(folder.files().is_empty());
    }
}
