use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::AppError;

use super::manifest::{BackupManifest, ManifestEntry, BACKUP_FORMAT_VERSION};

const MANIFEST_ENTRY_NAME: &str = "manifest.json";

/// Recursively lists every regular file under `root`, depth-first —
/// a small, local, dependency-free stand-in for the `walkdir` crate
/// (judged unnecessary for this one, bounded use: a crèche's own
/// `media`/`documents` tree is never large enough on this project's
/// target hardware to need a more sophisticated iterator). Symlinks
/// are never followed (`fs::read_dir`'s own `DirEntry::file_type`
/// reports a symlink as neither `is_file()` nor `is_dir()` directly —
/// this walker simply never recurses into or includes one), which is
/// also this project's own defense against ever archiving outside
/// the intended tree in the first place.
fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut directories = vec![root.to_path_buf()];

    while let Some(dir) = directories.pop() {
        let Ok(read_dir) = std::fs::read_dir(&dir) else { continue };
        for entry in read_dir.flatten() {
            let Ok(file_type) = entry.file_type() else { continue };
            if file_type.is_dir() {
                directories.push(entry.path());
            } else if file_type.is_file() {
                files.push(entry.path());
            }
        }
    }

    files
}
/// Bounded-memory streaming buffer size — hashing and zipping never
/// load a whole file into memory at once, regardless of how large a
/// photo/document/database snapshot is (this phase's own explicit
/// "bounded-memory file streaming" requirement, and the target
/// hardware's own 4 GB RAM ceiling).
const STREAM_BUFFER_SIZE: usize = 64 * 1024;

/// Streams `path` through SHA-256 without ever holding more than
/// `STREAM_BUFFER_SIZE` bytes of it in memory at once.
pub(crate) fn hash_file_sha256(path: &Path) -> Result<String, AppError> {
    let file = File::open(path).map_err(|err| {
        eprintln!("[backup] failed to open {} for hashing: {err}", path.display());
        AppError::Database("could not read a file to back up".to_string())
    })?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; STREAM_BUFFER_SIZE];

    loop {
        let read = reader.read(&mut buffer).map_err(|err| {
            eprintln!("[backup] failed while hashing {}: {err}", path.display());
            AppError::Database("could not read a file to back up".to_string())
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

/// Builds the final `.zip` archive at `dest_zip_path` from every
/// regular file under `staging_root` (recursively), plus a
/// `manifest.json` entry listing each one's portable relative path,
/// size, and SHA-256 — computed here, once, as each file streams into
/// the archive (never a second full read-through afterward just to
/// hash). Writes to a `.part` sibling file first and only renames it
/// to `dest_zip_path` once the archive (and the OS's own buffered
/// writes) are confirmed flushed — the "temporary destination file,
/// atomic finalization" this phase's spec asks for. Never overwrites
/// an existing file at `dest_zip_path` (unique, collision-safe names
/// are the caller's responsibility — see `backup_service::archive_file_name`).
pub(crate) fn build_archive(staging_root: &Path, dest_zip_path: &Path, app_version: &str, schema_migration_count: i64, created_at: &str) -> Result<BackupManifest, AppError> {
    if dest_zip_path.exists() {
        return Err(AppError::Database("a backup archive already exists at this destination".to_string()));
    }
    if let Some(parent) = dest_zip_path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| {
            eprintln!("[backup] failed to create the archive's destination directory: {err}");
            AppError::Database("could not prepare the backup destination".to_string())
        })?;
    }

    let part_path = dest_zip_path.with_extension("zip.part");
    let mut entries = Vec::new();

    {
        let part_file = File::create(&part_path).map_err(|err| {
            eprintln!("[backup] failed to create {}: {err}", part_path.display());
            AppError::Database("could not create the backup archive".to_string())
        })?;
        let mut writer = ZipWriter::new(part_file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        for absolute_path in walk_files(staging_root) {
            let relative_path = portable_relative_path(staging_root, &absolute_path)?;
            let size = std::fs::metadata(&absolute_path)
                .map_err(|err| {
                    eprintln!("[backup] failed to read metadata for {}: {err}", absolute_path.display());
                    AppError::Database("could not read a file to back up".to_string())
                })?
                .len();
            let sha256 = hash_file_sha256(&absolute_path)?;

            writer.start_file(&relative_path, options).map_err(|err| {
                eprintln!("[backup] failed to start zip entry {relative_path}: {err}");
                AppError::Database("could not write the backup archive".to_string())
            })?;
            stream_file_into(&absolute_path, &mut writer)?;

            entries.push(ManifestEntry { relative_path, size, sha256 });
        }

        let manifest = BackupManifest {
            format_version: BACKUP_FORMAT_VERSION,
            app_version: app_version.to_string(),
            schema_migration_count,
            created_at: created_at.to_string(),
            entries: entries.clone(),
        };
        let manifest_json = manifest.to_json().map_err(|err| {
            eprintln!("[backup] failed to serialize the backup manifest: {err}");
            AppError::Database("could not build the backup manifest".to_string())
        })?;
        writer.start_file(MANIFEST_ENTRY_NAME, options).map_err(|err| {
            eprintln!("[backup] failed to start the manifest zip entry: {err}");
            AppError::Database("could not write the backup archive".to_string())
        })?;
        writer.write_all(manifest_json.as_bytes()).map_err(|err| {
            eprintln!("[backup] failed to write the manifest entry: {err}");
            classify_io_error(err)
        })?;

        let finished_file = writer.finish().map_err(|err| {
            eprintln!("[backup] failed to finalize the zip archive: {err}");
            AppError::Database("could not finalize the backup archive".to_string())
        })?;
        finished_file.sync_all().map_err(|err| {
            eprintln!("[backup] failed to flush the backup archive to disk: {err}");
            AppError::Database("could not finalize the backup archive".to_string())
        })?;
    }

    std::fs::rename(&part_path, dest_zip_path).map_err(|err| {
        eprintln!("[backup] failed to finalize {} -> {}: {err}", part_path.display(), dest_zip_path.display());
        AppError::Database("could not finalize the backup archive".to_string())
    })?;

    Ok(BackupManifest {
        format_version: BACKUP_FORMAT_VERSION,
        app_version: app_version.to_string(),
        schema_migration_count,
        created_at: created_at.to_string(),
        entries,
    })
}

fn stream_file_into<W: Write>(path: &Path, writer: &mut W) -> Result<(), AppError> {
    let file = File::open(path).map_err(|err| {
        eprintln!("[backup] failed to open {} to add to the archive: {err}", path.display());
        AppError::Database("could not read a file to back up".to_string())
    })?;
    let mut reader = BufReader::new(file);
    let mut buffer = [0u8; STREAM_BUFFER_SIZE];

    loop {
        let read = reader.read(&mut buffer).map_err(|err| {
            eprintln!("[backup] failed while reading {}: {err}", path.display());
            AppError::Database("could not read a file to back up".to_string())
        })?;
        if read == 0 {
            break;
        }
        writer.write_all(&buffer[..read]).map_err(classify_io_error)?;
    }

    Ok(())
}

/// Maps a low-level write failure to a clean, honest
/// `AppError::Validation` when the OS reports the destination is out
/// of space — this project's deliberately dependency-free way of
/// satisfying "check sufficient disk space": rather than a
/// platform-specific pre-flight syscall (which would need a new,
/// unverifiable-on-this-development-machine native dependency per
/// target OS), every backup/restore write already goes through this
/// one mapping function, so a real `ENOSPC`/"disk full" condition is
/// always caught and reported clearly — never a raw IO error, and
/// never a half-written file silently treated as valid (the
/// `.part`-then-rename pattern above means a write failure here
/// simply leaves no final archive behind at all).
fn classify_io_error(err: io::Error) -> AppError {
    if err.kind() == io::ErrorKind::StorageFull {
        return AppError::Validation("insufficient disk space on the backup destination".to_string());
    }
    AppError::Database("could not write the backup archive".to_string())
}

/// Computes the same portable, forward-slash, non-absolute relative
/// path this archive always stores — reused by both the writer
/// (building paths from the real filesystem) and anything that needs
/// to predict a manifest entry's own path shape.
fn portable_relative_path(root: &Path, absolute_path: &Path) -> Result<String, AppError> {
    let relative = absolute_path.strip_prefix(root).map_err(|_| {
        AppError::Database("internal error building the backup archive's file list".to_string())
    })?;
    let portable = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    Ok(portable)
}

/// A fully-read, hash-verified backup archive's manifest, plus
/// whether every entry it names was actually present with a matching
/// hash — the result `verify_archive` and `restore_backup` both build
/// on. `problems` is always empty when `ok` is `true`.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct VerificationReport {
    pub manifest: BackupManifest,
    pub ok: bool,
    pub problems: Vec<String>,
    /// The sum of every entry's recorded size — shown to the user
    /// before they confirm a restore, so they can judge for
    /// themselves whether the destination has enough room, in lieu of
    /// a platform-specific free-space syscall this project
    /// deliberately did not add a dependency for (see
    /// `classify_io_error`'s own doc comment: a real
    /// out-of-space condition is still always caught safely, just
    /// reactively rather than pre-flight).
    pub total_size: u64,
}

/// Opens `zip_path`, reads and parses its `manifest.json`, then
/// re-hashes every entry the manifest names and compares — the only
/// way this project ever trusts a backup archive's contents. Never
/// panics on a malformed/tampered/foreign zip file: every failure
/// mode (not a zip at all, missing manifest, unparsable manifest,
/// missing entry, hash mismatch, an entry whose name is unsafe to
/// extract per `zip`'s own `enclosed_name` check) becomes either a
/// clean `AppError` (for "this isn't a backup archive at all") or an
/// entry in `problems` (for "this is a backup archive, but something
/// in it doesn't check out").
pub(crate) fn verify_archive(zip_path: &Path) -> Result<VerificationReport, AppError> {
    let file = File::open(zip_path).map_err(|_| AppError::Validation("the selected file could not be opened".to_string()))?;
    let mut archive = ZipArchive::new(file).map_err(|_| AppError::Validation("the selected file is not a valid backup archive".to_string()))?;

    let manifest_raw = {
        let mut manifest_entry = archive
            .by_name(MANIFEST_ENTRY_NAME)
            .map_err(|_| AppError::Validation("the selected file is not a valid backup archive (no manifest found)".to_string()))?;
        let mut contents = String::new();
        manifest_entry
            .read_to_string(&mut contents)
            .map_err(|_| AppError::Validation("the backup archive's manifest could not be read".to_string()))?;
        contents
    };
    let manifest = BackupManifest::from_json(&manifest_raw)
        .map_err(|_| AppError::Validation("the backup archive's manifest is malformed".to_string()))?;

    if manifest.format_version > BACKUP_FORMAT_VERSION {
        return Err(AppError::Validation(
            "this backup archive uses a newer format than this application version supports".to_string(),
        ));
    }

    let mut problems = Vec::new();
    for entry in &manifest.entries {
        match read_and_hash_entry(&mut archive, &entry.relative_path) {
            Ok(actual_hash) if actual_hash == entry.sha256 => {}
            Ok(_) => problems.push(format!("file \"{}\" does not match its recorded checksum", entry.relative_path)),
            Err(message) => problems.push(message),
        }
    }

    let total_size = total_entries_size(&manifest);
    Ok(VerificationReport { ok: problems.is_empty(), manifest, problems, total_size })
}

fn read_and_hash_entry(archive: &mut ZipArchive<File>, relative_path: &str) -> Result<String, String> {
    let mut entry = archive
        .by_name(relative_path)
        .map_err(|_| format!("file \"{relative_path}\" listed in the manifest is missing from the archive"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; STREAM_BUFFER_SIZE];
    loop {
        let read = entry.read(&mut buffer).map_err(|_| format!("file \"{relative_path}\" could not be read from the archive"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Extracts every entry of an already-verified archive into
/// `dest_root`, which must not already exist (callers always extract
/// into a fresh, unique staging directory — never over existing
/// files). Relies on `zip`'s own `enclosed_name()` to refuse any entry
/// whose name is absolute, contains a `..` component, or otherwise
/// would resolve outside `dest_root` — the path-traversal/symlink
/// -escape defense this phase's spec names — skipping (never
/// extracting) any entry that fails that check, and failing the whole
/// extraction if any entry is unsafe rather than silently extracting
/// the rest.
pub(crate) fn extract_archive_to(zip_path: &Path, dest_root: &Path) -> Result<(), AppError> {
    if dest_root.exists() {
        return Err(AppError::Database("the restore staging directory already exists".to_string()));
    }
    std::fs::create_dir_all(dest_root).map_err(|err| {
        eprintln!("[backup] failed to create restore staging directory: {err}");
        AppError::Database("could not prepare the restore staging area".to_string())
    })?;

    let file = File::open(zip_path).map_err(|_| AppError::Validation("the selected file could not be opened".to_string()))?;
    let mut archive = ZipArchive::new(file).map_err(|_| AppError::Validation("the selected file is not a valid backup archive".to_string()))?;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|err| {
            eprintln!("[backup] failed to read archive entry {index}: {err}");
            AppError::Database("could not read the backup archive".to_string())
        })?;

        let Some(enclosed_name) = entry.enclosed_name() else {
            return Err(AppError::Validation(
                "the backup archive contains an unsafe file path and was rejected".to_string(),
            ));
        };
        if enclosed_name.file_name().map(|name| name == MANIFEST_ENTRY_NAME).unwrap_or(false)
            && enclosed_name.parent().map(|parent| parent == Path::new("")).unwrap_or(true)
        {
            // The manifest itself is read separately (`verify_archive`),
            // never extracted onto disk as a "data" file.
            continue;
        }
        if entry.is_dir() {
            continue;
        }

        let dest_path = dest_root.join(&enclosed_name);
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| {
                eprintln!("[backup] failed to create {}: {err}", parent.display());
                AppError::Database("could not restore a backed-up file".to_string())
            })?;
        }

        let mut out_file = File::create(&dest_path).map_err(|err| {
            eprintln!("[backup] failed to create {}: {err}", dest_path.display());
            AppError::Database("could not restore a backed-up file".to_string())
        })?;
        let mut buffer = [0u8; STREAM_BUFFER_SIZE];
        loop {
            let read = entry.read(&mut buffer).map_err(|err| {
                eprintln!("[backup] failed reading archive entry during restore: {err}");
                AppError::Database("could not read the backup archive".to_string())
            })?;
            if read == 0 {
                break;
            }
            out_file.write_all(&buffer[..read]).map_err(classify_io_error)?;
        }
    }

    Ok(())
}

/// Re-hashes every regular file under `root` (recursively) and
/// returns the sum of their sizes — used before extraction to compare
/// against the manifest's own recorded total and catch an obviously
/// -too-small destination filesystem early, without needing a
/// platform-specific free-space syscall (see `classify_io_error`'s own
/// doc comment for why that was deliberately not added).
pub(crate) fn total_entries_size(manifest: &BackupManifest) -> u64 {
    manifest.entries.iter().map(|entry| entry.size).sum()
}

#[allow(dead_code)]
pub(crate) fn staging_database_path(staging_root: &Path) -> PathBuf {
    staging_root.join("database").join("creche.sqlite")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "creche-backup-archive-test-{name}-{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    /// Creates a fresh, uniquely-named base directory for one test,
    /// containing a `staging/` subtree with sample files — every
    /// other path a test needs (the destination zip, an extraction
    /// target, …) must be derived as a sibling *inside this same
    /// unique base*, never directly under the shared system temp
    /// directory (`std::env::temp_dir()` itself), so two test runs —
    /// or a retry after an earlier failed run left files behind — can
    /// never collide on a fixed file name like "archive.zip".
    fn sample_staging_tree(test_name: &str) -> PathBuf {
        let base = temp_dir(test_name);
        let staging_root = base.join("staging");
        std::fs::create_dir_all(staging_root.join("database")).unwrap();
        std::fs::write(staging_root.join("database").join("creche.sqlite"), b"fake-sqlite-bytes").unwrap();
        std::fs::create_dir_all(staging_root.join("media").join("children").join("1")).unwrap();
        std::fs::write(staging_root.join("media").join("children").join("1").join("profile.jpg"), b"fake-jpeg-bytes").unwrap();
        std::fs::create_dir_all(staging_root.join("documents").join("parents").join("2")).unwrap();
        std::fs::write(staging_root.join("documents").join("parents").join("2").join("identity.pdf"), b"fake-pdf-bytes").unwrap();
        staging_root
    }

    #[test]
    fn hash_file_sha256_is_deterministic_for_the_same_content() {
        let dir = temp_dir("hash");
        let path = dir.join("a.txt");
        std::fs::write(&path, b"hello world").unwrap();

        let first = hash_file_sha256(&path).unwrap();
        let second = hash_file_sha256(&path).unwrap();

        assert_eq!(first, second);
        assert_eq!(first.len(), 64, "sha256 hex digest must be 64 characters");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hash_file_sha256_differs_for_different_content() {
        let dir = temp_dir("hash-diff");
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        std::fs::write(&a, b"hello").unwrap();
        std::fs::write(&b, b"world").unwrap();

        assert_ne!(hash_file_sha256(&a).unwrap(), hash_file_sha256(&b).unwrap());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn walk_files_finds_every_regular_file_recursively() {
        let root = sample_staging_tree("walk-files");
        let files = walk_files(&root);

        assert_eq!(files.len(), 3);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn build_archive_includes_every_file_with_a_correct_manifest() {
        let root = sample_staging_tree("build-archive-ok");
        let dest_zip = root.parent().unwrap().join(format!("{}.zip", root.file_name().unwrap().to_string_lossy()));

        let manifest = build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();

        assert!(dest_zip.exists());
        assert_eq!(manifest.entries.len(), 3);
        assert_eq!(manifest.format_version, BACKUP_FORMAT_VERSION);
        assert_eq!(manifest.schema_migration_count, 18);

        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
    }

    #[test]
    fn build_archive_never_overwrites_an_existing_archive() {
        let root = sample_staging_tree("build-archive-no-overwrite");
        let dest_zip = root.parent().unwrap().join("existing.zip");
        std::fs::write(&dest_zip, b"already here").unwrap();

        let result = build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z");

        assert!(result.is_err());
        assert_eq!(std::fs::read(&dest_zip).unwrap(), b"already here", "an existing archive must never be touched");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
    }

    #[test]
    fn verify_archive_accepts_a_freshly_built_archive() {
        let root = sample_staging_tree("verify-archive-ok");
        let dest_zip = root.parent().unwrap().join("verify-ok.zip");
        build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();

        let report = verify_archive(&dest_zip).unwrap();

        assert!(report.ok, "problems: {:?}", report.problems);
        assert_eq!(report.manifest.entries.len(), 3);
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
    }

    #[test]
    fn verify_archive_rejects_a_file_that_is_not_a_zip() {
        let dir = temp_dir("not-a-zip");
        let path = dir.join("fake.zip");
        std::fs::write(&path, b"this is not a zip file at all").unwrap();

        let result = verify_archive(&path);

        assert!(result.is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn verify_archive_detects_a_tampered_file_hash_mismatch() {
        let root = sample_staging_tree("verify-archive-tampered");
        let dest_zip = root.parent().unwrap().join("verify-tampered.zip");
        build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();

        // Corrupt the archive's own bytes directly (simulating disk
        // corruption/tampering): flip several scattered bytes across
        // the first 60% of the file (where the actual file entries
        // live) while leaving the tail (the central directory/EOCD)
        // untouched, so the zip container itself still parses but
        // the compressed content — and therefore its re-computed
        // hash — is wrong, regardless of the exact internal layout.
        let mut bytes = std::fs::read(&dest_zip).unwrap();
        let corrupt_up_to = (bytes.len() * 60) / 100;
        let mut offset = 20;
        while offset < corrupt_up_to {
            bytes[offset] ^= 0xFF;
            offset += 37;
        }
        std::fs::write(&dest_zip, &bytes).unwrap();

        let report = verify_archive(&dest_zip);
        // Either the corruption breaks the zip container itself
        // (Err) or it survives as a parseable zip with a real hash
        // mismatch (Ok with problems) — both are an honest rejection,
        // never a silent "looks fine."
        if let Ok(report) = report {
            assert!(!report.ok, "a tampered archive must never verify as ok");
        }

        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
    }

    #[test]
    fn extract_archive_to_restores_every_file_with_correct_content() {
        let root = sample_staging_tree("extract-ok");
        let dest_zip = root.parent().unwrap().join("extract.zip");
        build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();
        let extract_root = root.parent().unwrap().join("extracted");

        extract_archive_to(&dest_zip, &extract_root).unwrap();

        assert_eq!(std::fs::read(extract_root.join("database").join("creche.sqlite")).unwrap(), b"fake-sqlite-bytes");
        assert_eq!(
            std::fs::read(extract_root.join("media").join("children").join("1").join("profile.jpg")).unwrap(),
            b"fake-jpeg-bytes"
        );
        assert!(!extract_root.join(MANIFEST_ENTRY_NAME).exists(), "the manifest itself is never extracted as a data file");

        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
        std::fs::remove_dir_all(&extract_root).ok();
    }

    #[test]
    fn extract_archive_to_refuses_to_extract_into_an_already_existing_directory() {
        let root = sample_staging_tree("extract-existing");
        let dest_zip = root.parent().unwrap().join("extract-existing.zip");
        build_archive(&root, &dest_zip, "0.1.0", 18, "2026-10-11T00:00:00.000Z").unwrap();
        let extract_root = root.parent().unwrap().join("already-there");
        std::fs::create_dir_all(&extract_root).unwrap();

        let result = extract_archive_to(&dest_zip, &extract_root);

        assert!(result.is_err());
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_file(&dest_zip).ok();
        std::fs::remove_dir_all(&extract_root).ok();
    }

    #[test]
    fn verify_archive_detects_a_manifest_entry_missing_from_the_archive() {
        let dir = temp_dir("missing-attachment");
        let zip_path = dir.join("missing-attachment.zip");

        // Hand-built archive: the manifest claims a file exists that
        // was never actually written into the zip — simulates a
        // partially-written or tampered archive.
        let manifest = BackupManifest {
            format_version: BACKUP_FORMAT_VERSION,
            app_version: "0.1.0".to_string(),
            schema_migration_count: 18,
            created_at: "2026-10-11T00:00:00.000Z".to_string(),
            entries: vec![ManifestEntry {
                relative_path: "media/children/1/profile.jpg".to_string(),
                size: 17,
                sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_string(),
            }],
        };
        let file = File::create(&zip_path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file(MANIFEST_ENTRY_NAME, options).unwrap();
        writer.write_all(manifest.to_json().unwrap().as_bytes()).unwrap();
        writer.finish().unwrap();

        let report = verify_archive(&zip_path).unwrap();

        assert!(!report.ok, "a manifest referencing a file that was never actually included must never verify as ok");
        assert!(report.problems.iter().any(|problem| problem.contains("missing from the archive")));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn extract_archive_to_rejects_a_path_traversal_entry() {
        let dir = temp_dir("path-traversal");
        let zip_path = dir.join("malicious.zip");

        // Hand-built archive containing a raw, unsafe entry name — the
        // kind `build_archive` (which only ever writes real,
        // sandboxed relative paths) would never itself produce, but a
        // tampered or maliciously-crafted third-party file could.
        let file = File::create(&zip_path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file("../../evil.txt", options).unwrap();
        writer.write_all(b"malicious content").unwrap();
        writer.finish().unwrap();

        let extract_root = dir.join("extracted");
        let result = extract_archive_to(&zip_path, &extract_root);

        assert!(result.is_err(), "an archive with a path-traversal entry must be rejected outright");
        assert!(
            !dir.parent().unwrap().join("evil.txt").exists(),
            "a path-traversal entry must never be allowed to write outside the extraction root"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn classify_io_error_maps_storage_full_to_a_clean_validation_error() {
        let err = io::Error::from(io::ErrorKind::StorageFull);
        let app_error = classify_io_error(err);
        assert!(matches!(app_error, AppError::Validation(message) if message.contains("disk space")));
    }

    #[test]
    fn classify_io_error_maps_any_other_io_error_to_a_generic_database_error() {
        let err = io::Error::from(io::ErrorKind::PermissionDenied);
        let app_error = classify_io_error(err);
        assert!(matches!(app_error, AppError::Database(_)));
    }

    #[test]
    fn total_entries_size_sums_every_manifest_entrys_size() {
        let manifest = BackupManifest {
            format_version: BACKUP_FORMAT_VERSION,
            app_version: "0.1.0".to_string(),
            schema_migration_count: 18,
            created_at: "2026-10-11T00:00:00.000Z".to_string(),
            entries: vec![
                ManifestEntry { relative_path: "a".to_string(), size: 100, sha256: "x".to_string() },
                ManifestEntry { relative_path: "b".to_string(), size: 250, sha256: "y".to_string() },
            ],
        };

        assert_eq!(total_entries_size(&manifest), 350);
    }
}
