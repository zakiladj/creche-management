use std::fs;
use std::path::Path;

use rand_core::{OsRng, RngCore};

use crate::error::AppError;

/// A small marker file written at the root of a configured external
/// (USB) destination the first time a backup succeeds there — its
/// only job is letting a later backup detect "a *different* drive is
/// now mounted at this same folder path" (e.g. two USB sticks that
/// both happen to mount as the same drive letter on Windows, or the
/// same volume name on macOS) rather than silently writing a backup
/// into the wrong place. This is a best-effort, software-only check —
/// not true hardware volume-serial identification (that would need a
/// platform-specific syscall this project deliberately avoids adding
/// a dependency for; see this phase's own final report for the
/// disclosed limitation) — but it is enough to catch the common,
/// realistic case this phase's spec actually describes.
const IDENTITY_FILE_NAME: &str = ".creche-backup-identity";

/// Validates that `path` is usable as a backup destination: it must
/// already exist as a directory (never silently created on a drive
/// that might not even be the one the user intended — "never
/// substitute an arbitrary drive or folder without user approval"),
/// and must accept a real write (a throwaway probe file is created
/// and immediately removed) — catching a read-only/permission-denied
/// destination *before* a slow backup attempt begins, not partway
/// through it.
pub(crate) fn validate_destination(path: &Path) -> Result<(), AppError> {
    if !path.is_dir() {
        return Err(AppError::Validation(
            "the chosen backup destination does not exist or is not a folder".to_string(),
        ));
    }

    let probe_path = path.join(".creche-backup-write-test");
    fs::write(&probe_path, b"ok").map_err(|err| {
        eprintln!("[backup] destination {} is not writable: {err}", path.display());
        AppError::Validation("the chosen backup destination is not writable".to_string())
    })?;
    let _ = fs::remove_file(&probe_path);

    Ok(())
}

/// Reads the identity token already stored at `destination_root`, if
/// any — `None` means either this destination has never had a
/// successful backup yet, or its marker file is missing/unreadable
/// (treated the same as "no token yet," never an error: a missing
/// marker on an otherwise-valid, user-approved folder must not block
/// a backup, only skip the "is this the same drive" cross-check for
/// this one run).
pub(crate) fn read_identity_token(destination_root: &Path) -> Option<String> {
    let marker_path = destination_root.join(IDENTITY_FILE_NAME);
    fs::read_to_string(&marker_path).ok().map(|value| value.trim().to_string())
}

/// Writes (or overwrites) the identity marker at `destination_root`
/// with `token`.
pub(crate) fn write_identity_token(destination_root: &Path, token: &str) -> Result<(), AppError> {
    let marker_path = destination_root.join(IDENTITY_FILE_NAME);
    fs::write(&marker_path, token).map_err(|err| {
        eprintln!("[backup] failed to write the identity marker at {}: {err}", marker_path.display());
        AppError::Database("could not write the backup destination's identity marker".to_string())
    })
}

/// Generates a fresh, random identity token — reuses the project's
/// existing `rand_core::OsRng` (already a dependency, for Argon2id
/// password salts) rather than adding a new RNG dependency just for
/// this. Not a security secret; only ever compared for equality to
/// detect a drive swap, never used as a cryptographic key.
pub(crate) fn generate_identity_token() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Free disk space remaining at `path`'s own filesystem/volume, in
/// bytes — backs the Settings UI's "Espace disponible" display, and
/// nothing load-bearing: every actual write in this feature is
/// already safe regardless of whether this figure is available or
/// accurate (`.part`-then-rename staging, plus `classify_io_error`'s
/// own reactive `ErrorKind::StorageFull` handling in `archive.rs`) —
/// this is purely informational, so the user can judge for themselves
/// *before* starting a slow backup whether a destination looks tight
/// on room. Returns `None` (never an error) if the underlying OS call
/// fails for any reason — a missing figure must never block a backup.
///
/// Platform note: the `cfg(unix)` branch (`libc::statvfs`) is
/// exercised by this module's own tests on this project's macOS
/// development machine. The `cfg(windows)` branch
/// (`GetDiskFreeSpaceExW`) is written to the same, extremely common,
/// well-documented Win32 API shape every comparable Rust crate uses
/// for this exact purpose, but — like every other Windows-specific
/// code path in this project — it has **not** been compiled or
/// exercised on an actual Windows machine; see this phase's own final
/// report for the disclosed verification gap.
#[cfg(unix)]
pub(crate) fn available_space(path: &Path) -> Option<u64> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if result != 0 {
        return None;
    }
    Some((stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
}

#[cfg(windows)]
pub(crate) fn available_space(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let mut free_bytes_available: u64 = 0;

    let success = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_bytes_available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };

    if success == 0 {
        None
    } else {
        Some(free_bytes_available)
    }
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn available_space(_path: &Path) -> Option<u64> {
    None
}

/// Whether `destination_root` is still the same destination
/// previously configured — `true` whenever no token has been
/// recorded for this destination yet (nothing to contradict), or the
/// stored token matches what is actually on disk; `false` only when a
/// token *was* recorded before and the destination's own marker file
/// now disagrees with it (a different drive is mounted at this path).
pub(crate) fn identity_matches(destination_root: &Path, expected_token: Option<&str>) -> bool {
    let Some(expected) = expected_token else {
        return true;
    };
    match read_identity_token(destination_root) {
        Some(actual) => actual == expected,
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "creche-backup-destination-test-{name}-{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn validate_destination_rejects_a_path_that_does_not_exist() {
        let path = std::env::temp_dir().join("creche-backup-destination-test-missing-xyz");
        assert!(validate_destination(&path).is_err());
    }

    #[test]
    fn validate_destination_accepts_a_writable_existing_directory() {
        let dir = temp_dir("writable");
        assert!(validate_destination(&dir).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Unix-only (not compiled or exercised for the Windows target in
    /// this environment — see this phase's own disclosed Windows
    /// -verification gap): a directory with its write bit removed
    /// must fail the write-probe cleanly, never panic. Restores
    /// permissions before cleanup so `remove_dir_all` itself can still
    /// delete it.
    #[cfg(unix)]
    #[test]
    fn validate_destination_rejects_a_read_only_directory() {
        use std::os::unix::fs::PermissionsExt;

        let dir = temp_dir("read-only");
        let mut permissions = std::fs::metadata(&dir).unwrap().permissions();
        permissions.set_mode(0o500); // read + execute, no write
        std::fs::set_permissions(&dir, permissions).unwrap();

        let result = validate_destination(&dir);

        let mut restored = std::fs::metadata(&dir).unwrap().permissions();
        restored.set_mode(0o700);
        std::fs::set_permissions(&dir, restored).unwrap();
        std::fs::remove_dir_all(&dir).ok();

        // Root (and some sandboxed CI/dev environments) can bypass
        // Unix write permissions entirely — in that case the probe
        // write genuinely succeeds, which is not a bug in
        // `validate_destination` itself, just this sandbox's own
        // privilege level. Only assert the rejection when running as
        // a non-root, permission-respecting user.
        if unsafe { libc::geteuid() } != 0 {
            assert!(result.is_err(), "a genuinely read-only directory must fail the write probe");
        }
    }

    #[test]
    fn write_and_read_identity_token_round_trip() {
        let dir = temp_dir("roundtrip");
        let token = generate_identity_token();

        write_identity_token(&dir, &token).unwrap();
        let read_back = read_identity_token(&dir);

        assert_eq!(read_back.as_deref(), Some(token.as_str()));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn generate_identity_token_produces_different_values_each_time() {
        let a = generate_identity_token();
        let b = generate_identity_token();
        assert_ne!(a, b);
    }

    #[test]
    fn available_space_returns_a_plausible_positive_value_for_an_existing_directory() {
        let dir = temp_dir("available-space");
        let space = available_space(&dir);
        assert!(space.is_some(), "the development machine's own filesystem must report some free space");
        assert!(space.unwrap() > 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn available_space_returns_none_for_a_path_that_does_not_exist() {
        let path = std::env::temp_dir().join("creche-backup-destination-test-does-not-exist-at-all-xyz");
        assert_eq!(available_space(&path), None);
    }

    #[test]
    fn identity_matches_is_true_when_no_token_was_ever_recorded() {
        let dir = temp_dir("no-token");
        assert!(identity_matches(&dir, None));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn identity_matches_is_true_when_the_same_destination_still_has_the_expected_token() {
        let dir = temp_dir("same-drive");
        let token = generate_identity_token();
        write_identity_token(&dir, &token).unwrap();

        assert!(identity_matches(&dir, Some(&token)));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn identity_matches_is_false_when_a_different_drive_is_mounted_at_the_same_path() {
        let dir = temp_dir("swapped-drive");
        let original_token = generate_identity_token();
        // Simulates a different USB stick now mounted where the
        // configured one used to be: its own, different marker.
        write_identity_token(&dir, "a-completely-different-token").unwrap();

        assert!(!identity_matches(&dir, Some(&original_token)));
        std::fs::remove_dir_all(&dir).ok();
    }
}
