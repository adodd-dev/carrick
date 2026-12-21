use std::{collections::HashSet, fs, path::PathBuf};

#[derive(Default)]
pub struct Selection {
    pub files: Vec<File>,
    pub skipped: Vec<(PathBuf, &'static str)>,
}

pub struct File {
    pub path: PathBuf,
    pub bytes: u64,
    canonical: PathBuf,
}

pub type Batch = Vec<Result<File, (PathBuf, &'static str)>>;

// Only this step touches the disk. Run it off the window thread.
pub fn inspect(paths: Vec<PathBuf>) -> Batch {
    paths
        .into_iter()
        .map(|path| {
            let metadata = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err((path, "File not found"));
                }
                Err(_) => return Err((path, "Could not read file information")),
            };
            if metadata.is_symlink() {
                return Err((path, "This is a link. Choose the original file"));
            }
            if metadata.is_dir() {
                return Err((path, "Choose files inside this folder"));
            }
            if !metadata.is_file() {
                return Err((path, "Choose a regular file"));
            }
            // Metadata can be visible even when another program denies reads.
            let Ok(file) = fs::File::open(&path) else {
                return Err((path, "Could not open this file"));
            };
            let Ok(metadata) = file.metadata() else {
                return Err((path, "Could not read file information"));
            };
            let Ok(canonical) = fs::canonicalize(&path) else {
                return Err((path, "Could not resolve the file path"));
            };
            Ok(File {
                path,
                bytes: metadata.len(),
                canonical,
            })
        })
        .collect()
}

impl Selection {
    pub fn add(&mut self, batch: Batch) {
        let mut seen: HashSet<_> = self.files.iter().map(|f| f.canonical.clone()).collect();
        for result in batch {
            match result {
                Ok(file) if seen.insert(file.canonical.clone()) => self.files.push(file),
                Ok(file) => self.skipped.push((file.path, "File already selected")),
                Err(skipped) => self.skipped.push(skipped),
            }
        }
    }

    pub fn total(&self) -> u128 {
        self.files.iter().map(|f| u128::from(f.bytes)).sum()
    }

    pub fn remove(&mut self, index: usize) {
        self.files.remove(index);
    }
}

pub fn size_label(bytes: u128) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for next in ["kB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"] {
        if value < 999.95 {
            break;
        }
        value /= 1000.0;
        unit = next;
    }
    let number = format!("{value:.1}");
    format!("{} {unit}", number.trim_end_matches(".0"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[cfg(unix)]
    #[test]
    fn links_direct_people_to_the_original_file() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let original = dir.path().join("original");
        let link = dir.path().join("link");
        fs::write(&original, b"contents")?;
        std::os::unix::fs::symlink(&original, &link)?;
        let mut list = Selection::default();
        list.add(inspect(vec![link, original]));
        assert_eq!(list.files.len(), 1);
        assert!(list.skipped[0].1.contains("original"));
        Ok(())
    }

    #[test]
    fn queued_batches_keep_all_the_skip_reasons() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut list = Selection::default();
        list.add(inspect(vec![dir.path().into()]));
        list.add(inspect(vec![dir.path().join("missing")]));
        assert_eq!(list.skipped.len(), 2);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn skips_a_file_locked_against_reading() -> std::io::Result<()> {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("locked");
        fs::write(&path, b"private")?;
        let _guard = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)?;
        let mut list = Selection::default();
        list.add(inspect(vec![path]));
        assert!(list.files.is_empty());
        assert_eq!(list.skipped.len(), 1);
        Ok(())
    }

    #[test]
    fn sizes_use_decimal_units_without_rounding_small_files_to_zero() {
        assert_eq!(size_label(0), "0 B");
        assert_eq!(size_label(127), "127 B");
        assert_eq!(size_label(1_500), "1.5 kB");
        assert_eq!(size_label(999_999), "1 MB");
        assert_eq!(size_label(50_000_000_000), "50 GB");
    }

    #[test]
    fn removal_only_changes_the_list_and_allows_reselection() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("keep.dat");
        fs::write(&path, b"original")?;
        let mut list = Selection::default();
        list.add(inspect(vec![path.clone()]));
        list.remove(0);
        assert!(list.files.is_empty());
        assert_eq!(list.total(), 0);
        assert_eq!(fs::read(&path)?, b"original");
        list.add(inspect(vec![path]));
        assert_eq!(list.total(), 8);
        Ok(())
    }

    #[test]
    fn explains_skipped_paths_and_accepts_empty_files() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let empty = dir.path().join("empty");
        fs::write(&empty, b"")?;
        let mut list = Selection::default();
        list.add(inspect(vec![
            dir.path().into(),
            empty.clone(),
            dir.path().join("gone"),
            empty,
        ]));
        assert_eq!(list.files.len(), 1);
        assert_eq!(list.total(), 0);
        assert_eq!(list.skipped.len(), 3);
        assert!(list.skipped[0].1.contains("folder"));
        assert!(list.skipped[1].1.contains("found"));
        assert!(list.skipped[2].1.contains("already"));
        Ok(())
    }

    #[test]
    fn keeps_order_and_counts_each_path_once_across_batches() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let first = dir.path().join("z.txt");
        let second = dir.path().join("a.txt");
        fs::write(&first, b"hi")?;
        fs::write(&second, b"hello")?;

        let mut list = Selection::default();
        list.add(inspect(vec![first.clone(), first.clone()]));
        list.add(inspect(vec![second.clone(), first.clone()]));
        assert_eq!(list.files.len(), 2);
        assert_eq!(list.files[0].path, first);
        assert_eq!(list.files[1].path, second);
        assert_eq!(list.total(), 7);
        Ok(())
    }
}
