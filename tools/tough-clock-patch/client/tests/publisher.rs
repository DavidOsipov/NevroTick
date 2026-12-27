// SPDX-License-Identifier: GPL-2.0-only
//! Read an original Python TUF repository using the public verification client.
//! The two pinned histories use the same role keys and version numbers.
//! Their signed timestamps commit to different snapshots. No signing or network.

#![forbid(unsafe_code)]

use jiff::Timestamp;
use std::error::Error as StdError;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use tokio::runtime::{Builder, Runtime};
use tough::error::Error;
use tough::schema::RoleType;
use tough::{FilesystemTransport, IntoVec, Limits, Repository, RepositoryLoader, TargetName};
use url::Url;

/// Unexpected setup or verification errors fail the test at the caller.
type Check<T = ()> = Result<T, Box<dyn StdError>>;

const PYTHON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/python-tuf");
const LEGACY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/upstream/tough/tests/data/tuf-reference-impl"
);
const BEFORE: &str = "2029-12-31T23:59:59.999999999Z";
const EXPIRY: &str = "2030-01-01T00:00:00Z";
const TARGET: &[u8; 31] = b"This is an example target file.";

/// Use a pinned offline root and independent test-owned state. Propagate
/// URL or instant construction failures before invoking the client.
fn verifier<'a>(
    anchor: &'a impl AsRef<[u8]>,
    mirror: &Path,
    state: &Path,
    instant: &str,
) -> Check<RepositoryLoader<'a>> {
    let url: Url = Url::from_directory_path(mirror).map_err(|()| "mirror URL")?;
    let utc: Timestamp = instant.parse()?;
    let limits: Limits = Limits::default();
    assert!(limits.max_snapshot_size > 556);
    Ok(RepositoryLoader::new(anchor, url.clone(), url)
        .verification_time(utc)
        .limits(limits)
        .transport(FilesystemTransport)
        .datastore(state))
}

/// Observe every state entry before any repair or cleanup. Unexpected
/// types or names, missing roles, and failed directory reads fail the trial.
fn check_store(state: &Path, names: &[&str]) -> Check {
    let mut found: Vec<OsString> = Vec::new();
    for result in fs::read_dir(state)? {
        let entry: fs::DirEntry = result?;
        assert!(entry.file_type()?.is_file());
        found.push(entry.file_name());
    }
    found.sort();
    let mut expected: Vec<OsString> = names.iter().map(OsString::from).collect();
    expected.sort();
    assert_eq!(found, expected);
    Ok(())
}

/// Require a stream refusal for the intended file. An open error, a
/// different path, or a different nested error type cannot satisfy it.
fn stream_error<'a>(failure: &'a Error, expected: &Url) -> Check<&'a Error> {
    let Error::Transport { url, source, .. } = failure else {
        return Err("expected stream refusal".into());
    };
    assert_eq!(url, expected);
    assert_eq!(source.url(), expected.as_str());
    let cause: &(dyn StdError + 'static) = source.source().ok_or("unattributed stream refusal")?;
    cause
        .downcast_ref::<Error>()
        .ok_or_else(|| "missing verifier refusal".into())
}

/// Require complete verified bytes for the direct target after recovery.
fn check_target(runtime: &Runtime, repo: &Repository, name: &TargetName) -> Check {
    let stream = runtime
        .block_on(repo.read_target(name))?
        .ok_or("absent target")?;
    assert_eq!(runtime.block_on(stream.into_vec())?.as_slice(), TARGET);
    Ok(())
}

/// A rejected snapshot may commit its authenticated timestamp. Confirm
/// the exact cause and bytes before restoring only the remote snapshot.
/// The 556-byte history lists root.json; the 515-byte history omits it.
/// Each trial therefore starts from a separate empty datastore.
#[test]
fn equal_versions_require_the_signed_snapshot() -> Check {
    let runtime: Runtime = Builder::new_current_thread()
        .max_blocking_threads(1)
        .build()?;
    let name: TargetName = TargetName::new("file1.txt")?;
    for (origin, other, size, other_size) in [
        (PYTHON, LEGACY, 515_usize, 556_usize),
        (LEGACY, PYTHON, 556_usize, 515_usize),
    ] {
        let work: TempDir = TempDir::new()?;
        let state: PathBuf = work.path().join("state");
        let mirror: PathBuf = work.path().join("mirror");
        fs::create_dir(&state)?;
        fs::create_dir(&mirror)?;
        let metadata: PathBuf = Path::new(origin).join("metadata");
        let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
        let timestamp: Vec<u8> = fs::read(metadata.join("timestamp.json"))?;
        let snapshot: Vec<u8> = fs::read(metadata.join("snapshot.json"))?;
        assert_eq!(snapshot.len(), size);
        for role in ["timestamp.json", "targets.json", "role1.json", "role2.json"] {
            fs::copy(metadata.join(role), mirror.join(role))?;
        }
        fs::copy(
            Path::new(origin).join("targets/file1.txt"),
            mirror.join("file1.txt"),
        )?;
        let file: PathBuf = mirror.join("snapshot.json");
        let url: Url = Url::from_file_path(&file).map_err(|()| "snapshot URL")?;
        let peer_snapshot: Vec<u8> = fs::read(Path::new(other).join("metadata/snapshot.json"))?;
        assert_eq!(peer_snapshot.len(), other_size);
        fs::write(&file, &peer_snapshot)?;
        assert_eq!(fs::read(&file)?, peer_snapshot);

        let failure: Error = runtime
            .block_on(verifier(&root, &mirror, &state, BEFORE)?.load())
            .expect_err("the other signed version-one snapshot passed");
        let cause: &Error = stream_error(&failure, &url)?;
        if origin == PYTHON {
            assert!(matches!(
                cause,
                Error::MaxSizeExceeded {
                    max_size: 515,
                    specifier: "timestamp.json",
                    ..
                }
            ));
        } else {
            assert!(
                matches!(cause, Error::HashMismatch {context,calculated,expected,..}
                if context == url.as_str()
                && calculated == "8f88e2ba48b412c3843e9bb26e1b6f8fc9e98aceb0fbaa97ba37b4c98717d7ab"
                && expected == "1f72d907a95612ecbea8b6f7c7e88c2782a2e0a6e9ac6332e8ec89edb9d83a06")
            );
        }
        check_store(&state, &["root.json", "timestamp.json"])?;
        assert_eq!(fs::read(state.join("timestamp.json"))?, timestamp);

        fs::write(&file, &snapshot)?;
        let repo: Repository =
            runtime.block_on(verifier(&root, &mirror, &state, BEFORE)?.load())?;
        assert_eq!(repo.timestamp().signed.version.get(), 1);
        assert_eq!(repo.snapshot().signed.version.get(), 1);
        assert_eq!(
            repo.snapshot().signed.meta.contains_key("root.json"),
            origin == LEGACY
        );
        check_target(&runtime, &repo, &name)?;
        if origin == PYTHON {
            check_changed_target(&runtime, &repo, &name, &mirror)?;
        }
        drop(repo);
        check_store(
            &state,
            &[
                "root.json",
                "timestamp.json",
                "snapshot.json",
                "targets.json",
                "role1.json",
                "role2.json",
            ],
        )?;
        assert_eq!(fs::read(state.join("timestamp.json"))?, timestamp);
        assert_eq!(fs::read(state.join("snapshot.json"))?, snapshot);
        work.close()?;
    }
    Ok(())
}

/// A changed target of the same length fails when consumed, even after
/// a verified read. Restore it for the caller's final healthy observation.
fn check_changed_target(
    runtime: &Runtime,
    repo: &Repository,
    name: &TargetName,
    mirror: &Path,
) -> Check {
    let target: PathBuf = mirror.join("file1.txt");
    let url: Url = Url::from_file_path(&target).map_err(|()| "target URL")?;
    let mut changed: [u8; 31] = *TARGET;
    changed[0] = b't';
    fs::write(&target, changed)?;
    let stream = runtime
        .block_on(repo.read_target(name))?
        .ok_or("missing changed target")?;
    let failure: Error = runtime
        .block_on(stream.into_vec())
        .expect_err("wrong target admitted");
    assert!(
        matches!(stream_error(&failure, &url)?, Error::HashMismatch { context, calculated, expected, .. }
        if context == url.as_str()
        && calculated == "622c9ae14347d735db1dfea36eb2065226040db15cf8d9f8442df0a03746e772"
        && expected == "65b8c67f51c993d898250f40aa57a317d854900b3a04895464313e48785440da")
    );
    fs::write(target, TARGET)?;
    check_target(runtime, repo, name)
}

/// At equality the root has been retained but no subsequent role may
/// enter the cold store. All setup failures propagate separately.
#[test]
fn python_root_expires_before_timestamp_admission() -> Check {
    let runtime: Runtime = Builder::new_current_thread()
        .max_blocking_threads(1)
        .build()?;
    let work: TempDir = TempDir::new()?;
    let metadata: PathBuf = Path::new(PYTHON).join("metadata");
    let anchor: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
    let failure: Error = runtime
        .block_on(verifier(&anchor, &metadata, work.path(), EXPIRY)?.load())
        .expect_err("expired root proceeded");
    assert!(matches!(
        failure,
        Error::ExpiredMetadata {
            role: RoleType::Root,
            ..
        }
    ));
    check_store(work.path(), &["root.json"])?;
    work.close()?;
    Ok(())
}
