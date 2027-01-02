// SPDX-License-Identifier: GPL-2.0-only
//! Consume the rotated, delegated output of Python TUF's manual repository example.
//! Public test roles, fixed instants and disposable files. Never execute the target.
#![forbid(unsafe_code)]

use jiff::Timestamp;
use std::error::Error as StdError;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use tempfile::TempDir;
use tokio::runtime::{Builder, Runtime};
use tough::error::Error;
use tough::schema::{self, RoleType, Root, Signed, Targets};
use tough::{
    FilesystemTransport, IntoVec, Prefix, Repository, RepositoryLoader, TargetName, Transport,
    TransportError, TransportErrorKind, TransportStream,
};
use url::Url;

/// Setup, filesystem, runtime and unexpected verification failures reach the test caller.
type Check<T = ()> = Result<T, Box<dyn StdError>>;
const ISSUED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/manual");
const TARGET: &[u8; 14629] = include_bytes!("../manual/basic_repo.py.txt");
const NAME: &str = "manual_repo/basic_repo.py";
const DIGEST: &str = "a3246f1e73f7b5b7e4c9df47c726bb1765bb655879d5e49e6ed88fcffb41f330";
const EXPIRY: &str = "2026-12-30T21:35:04Z";
const CURRENT: [&str; 6] = [
    "1.root.json",
    "2.root.json",
    "timestamp.json",
    "2.snapshot.json",
    "2.targets.json",
    "1.python-scripts.json",
];

/// Require the exact flat file list and reject links or special entries.
fn inventory(directory: &Path, names: &[&str]) -> Check {
    let mut actual: Vec<OsString> = Vec::new();
    for result in fs::read_dir(directory)? {
        let entry: fs::DirEntry = result?;
        assert!(entry.file_type()?.is_file());
        actual.push(entry.file_name());
    }
    actual.sort();
    let mut wanted: Vec<OsString> = names.iter().map(OsString::from).collect();
    wanted.sort();
    assert_eq!(actual, wanted);
    Ok(())
}

/// Require exactly one directory and its complete contents, including the
/// possible empty intermediate directory after a failed streamed download.
fn nested(parent: &Path, files: &[&str]) -> Check {
    let mut entries: fs::ReadDir = fs::read_dir(parent)?;
    let only: fs::DirEntry = entries.next().ok_or("missing parent")??;
    assert!(
        only.file_type()?.is_dir() && only.file_name() == "manual_repo" && entries.next().is_none()
    );
    inventory(&only.path(), files)
}

/// Publish only the current role set to a private mirror. Keep the reference
/// path literal independent of the client's output naming algorithm.
fn mirror(directory: &Path) -> Check {
    fs::create_dir(directory)?;
    for file in CURRENT {
        fs::copy(Path::new(ISSUED).join(file), directory.join(file))?;
    }
    let targets: PathBuf = directory.join("targets/manual_repo");
    fs::create_dir_all(&targets)?;
    fs::write(targets.join(format!("{DIGEST}.basic_repo.py")), TARGET)?;
    Ok(())
}

/// Fresh store and independent test-owned root for each consumer. The caller
/// supplies a fixture instant. Never derive it from untrusted metadata.
fn open(runtime: &Runtime, directory: &Path, state: &Path, now: Timestamp) -> Check<Repository> {
    observe(runtime, directory, state, now, FilesystemTransport)
}

/// Keep trust, loader, data checks and time fixed when observing first reads.
/// The transport may be cloned. The loader owns it until the consumer retires.
fn observe(
    runtime: &Runtime,
    directory: &Path,
    state: &Path,
    now: Timestamp,
    transport: impl Transport + 'static,
) -> Check<Repository> {
    fs::create_dir(state)?;
    let trust: &[u8] = include_bytes!("../manual/1.root.json");
    let metadata: Url = Url::from_directory_path(directory).map_err(|()| "metadata URL")?;
    let targets: Url = metadata.join("targets/")?;
    let repo: Repository = runtime.block_on(
        RepositoryLoader::new(&trust, metadata, targets)
            .verification_time(now)
            .datastore(state)
            .transport(transport)
            .load(),
    )?;
    assert_eq!(repo.root().signed.version.get(), 2);
    assert!(repo.root().signed.consistent_snapshot);
    assert_eq!(repo.timestamp().signed.version.get(), 2);
    assert_eq!(repo.snapshot().signed.version.get(), 2);
    assert_eq!(repo.targets().signed.version.get(), 2);
    assert!(repo.targets().signed.targets.is_empty());
    let role: &schema::DelegatedRole = repo
        .delegated_role("python-scripts")
        .ok_or("absent delegation")?;
    let delegated: &Signed<Targets> = role.targets.as_ref().ok_or("unloaded role")?;
    assert_eq!(delegated.signed.version.get(), 1);
    let name: TargetName = TargetName::new(NAME)?;
    assert_eq!(delegated.signed.targets.len(), 1);
    assert_eq!(
        delegated
            .signed
            .targets
            .get(&name)
            .ok_or("absent target")?
            .length,
        14629
    );
    inventory(
        state,
        &[
            "root.json",
            "timestamp.json",
            "snapshot.json",
            "targets.json",
            "1.python-scripts.json",
        ],
    )?;
    Ok(repo)
}

/// Use a single blocking worker to carry out bounded reads of local fixture files.
fn runtime() -> Check<Runtime> {
    Ok(Builder::new_current_thread()
        .max_blocking_threads(1)
        .build()?)
}

/// Consume and compare the complete published target, including the last chunk.
fn consume(runtime: &Runtime, repo: &Repository, name: &TargetName) -> Check {
    // The return uses an opaque impl Stream. Consume it once without boxing.
    let stream = runtime
        .block_on(repo.read_target(name))?
        .ok_or("absent target")?;
    assert_eq!(runtime.block_on(stream.into_vec())?.as_slice(), TARGET);
    Ok(())
}

/// Require only the reference metadata and original bytes from a separate store.
/// No mirror is accessible at the original location when the second loader runs.
#[test]
fn delegated_directory_survives_a_cold_handoff() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let origin: PathBuf = work.path().join("origin");
    mirror(&origin)?;
    let expiry: Timestamp = EXPIRY.parse()?;
    let before: Timestamp = expiry.checked_sub(jiff::SignedDuration::from_nanos(1))?;
    let name: TargetName = TargetName::new(NAME)?;
    let preview: Repository = open(&runtime, &origin, &work.path().join("preview"), before)?;
    consume(&runtime, &preview, &name)?;
    // Even unsupported spellings for unlisted targets keep the public absence
    // result. Consistent layout applies only once a signed target was found.
    for spelling in [
        "name_1/x-~/healthy.bin",
        "other/name with space",
        "other/data#file",
    ] {
        let absent: TargetName = TargetName::new(spelling)?;
        assert!(runtime.block_on(preview.read_target(&absent))?.is_none());
    }
    let handoff: PathBuf = work.path().join("handoff");
    let artifacts: PathBuf = handoff.join("targets");
    fs::create_dir(&handoff)?;
    runtime.block_on(preview.cache(&handoff, &artifacts, None::<&[&str]>, true))?;
    drop(preview);
    fs::rename(&origin, work.path().join("disconnected"))?;
    let leaf: String = format!("{DIGEST}.basic_repo.py");
    nested(&artifacts, &[&leaf])?;
    assert_eq!(fs::read(artifacts.join("manual_repo").join(&leaf))?, TARGET);
    for file in CURRENT {
        assert_eq!(
            fs::read(handoff.join(file))?,
            fs::read(Path::new(ISSUED).join(file))?
        );
    }
    let stale: PathBuf = work.path().join("stale");
    let refusal: Error = *open(&runtime, &handoff, &stale, expiry)
        .expect_err("expired timestamp")
        .downcast::<Error>()?;
    assert!(matches!(
        refusal,
        Error::ExpiredMetadata {
            role: RoleType::Timestamp,
            ..
        }
    ));
    inventory(&stale, &["root.json"])?;
    let offline: Repository = open(&runtime, &handoff, &work.path().join("maintenance"), before)?;
    consume(&runtime, &offline, &name)?;
    for (dir, prefix, filename) in [
        ("plain", Prefix::None, "basic_repo.py"),
        ("prefixed", Prefix::Digest, leaf.as_str()),
    ] {
        let out: PathBuf = work.path().join(dir);
        fs::create_dir(&out)?;
        runtime.block_on(offline.save_target(&name, &out, prefix))?;
        nested(&out, &[filename])?;
        assert_eq!(fs::read(out.join("manual_repo").join(filename))?, TARGET);
    }
    drop(offline);
    drop(runtime);
    work.close()?;
    Ok(())
}

/// A missing canonical path is a transport error even if the old spelling exists.
fn missing(error: &Error, requested: &Url) -> Check {
    let Error::Transport { url, source, .. } = error else {
        return Err(format!("unexpected error: {error:?}").into());
    };
    assert_eq!(url, requested);
    assert_eq!(source.kind(), TransportErrorKind::FileNotFound);
    assert_eq!(source.url(), requested.as_str());
    Ok(())
}

/// Require a digest mismatch on the complete intended stream. A path,
/// metadata or open error must not pass for a body refusal.
fn changed(error: &Error, requested: &Url) -> Check {
    let Error::Transport { url, source, .. } = error else {
        return Err("expected stream refusal".into());
    };
    assert_eq!(url, requested);
    assert_eq!(source.url(), requested.as_str());
    let cause: &(dyn StdError + 'static) = source.source().ok_or("missing digest cause")?;
    assert!(matches!(
        cause.downcast_ref::<Error>(),
        Some(Error::HashMismatch { context,expected,calculated,.. })
        if context == url.as_str()
            && expected == DIGEST
            && calculated == "72ab9e5070dd67f20619d788e80cc436ed5a014725318d04f6fd22d75304a6ea"));
    Ok(())
}

/// Leave the obsolete layout populated with authentic bytes. Absence and a
/// changed final byte must each refuse before publication, followed by recovery.
#[test]
fn only_the_issued_path_and_complete_target_are_usable() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let origin: PathBuf = work.path().join("origin");
    mirror(&origin)?;
    let now: Timestamp = "2026-12-30T19:00:00Z".parse()?;
    let repo: Repository = open(&runtime, &origin, &work.path().join("preview"), now)?;
    let name: TargetName = TargetName::new(NAME)?;
    let targets: PathBuf = origin.join("targets");
    let addressed: PathBuf = targets.join(format!("manual_repo/{DIGEST}.basic_repo.py"));
    let expected: Url = Url::from_file_path(&addressed).map_err(|()| "target URL")?;
    let old: PathBuf = targets.join(format!("{DIGEST}.{NAME}"));
    fs::create_dir(old.parent().ok_or("old target path")?)?;
    fs::rename(&addressed, &old)?;
    let output: PathBuf = work.path().join("out");
    fs::create_dir(&output)?;
    let refusal: Error = runtime
        .block_on(repo.read_target(&name))
        .err()
        .ok_or("layout alias")?;
    missing(&refusal, &expected)?;
    for prefix in [Prefix::Digest, Prefix::None] {
        let error: Error = runtime
            .block_on(repo.save_target(&name, &output, prefix))
            .expect_err("alias saved");
        missing(&error, &expected)?;
        inventory(&output, &[])?;
    }
    let roles: PathBuf = work.path().join("roles");
    let files: PathBuf = work.path().join("files");
    let cache: Error = runtime
        .block_on(repo.cache(&roles, &files, Some(&[NAME]), true))
        .expect_err("alias cached");
    missing(&cache, &expected)?;
    inventory(&roles, &[])?;
    inventory(&files, &[])?;

    fs::copy(&old, &addressed)?;
    consume(&runtime, &repo, &name)?;
    let mut edited: Vec<u8> = TARGET.to_vec();
    assert_eq!(edited.pop(), Some(b'\n'));
    edited.push(b'!');
    fs::write(&addressed, edited)?;
    // The return uses an opaque impl Stream. Consume it once without boxing.
    let stream = runtime
        .block_on(repo.read_target(&name))?
        .ok_or("absent stream")?;
    changed(
        &runtime
            .block_on(stream.into_vec())
            .expect_err("altered bytes"),
        &expected,
    )?;
    let error: Error = runtime
        .block_on(repo.save_target(&name, &output, Prefix::Digest))
        .expect_err("altered output");
    changed(&error, &expected)?;
    nested(&output, &[])?;
    let error: Error = runtime
        .block_on(repo.cache(&roles, &files, Some(&[NAME]), true))
        .expect_err("altered cache");
    changed(&error, &expected)?;
    nested(&files, &[])?;
    inventory(&roles, &[])?;
    fs::copy(&old, &addressed)?;
    consume(&runtime, &repo, &name)?;
    runtime.block_on(repo.cache(&roles, &files, Some(&[NAME]), true))?;
    assert_eq!(
        fs::read(files.join(addressed.strip_prefix(&targets)?))?,
        TARGET
    );
    drop(repo);
    drop(runtime);
    work.close()?;
    Ok(())
}

/// Drop only the original-only or successor-only public approval in a disposable
/// mirror. Check the other role still accepts the exact unmodified payload.
#[test]
fn both_root_generations_must_approve_the_handoff() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let origin: PathBuf = work.path().join("origin");
    mirror(&origin)?;
    let now: Timestamp = "2026-12-30T19:00:00Z".parse()?;
    let first: Signed<Root> = serde_json::from_slice(include_bytes!("../manual/1.root.json"))?;
    let file: PathBuf = origin.join("2.root.json");
    let original: Vec<u8> = fs::read(&file)?;
    let next: Signed<Root> = serde_json::from_slice(&original)?;
    assert_eq!(next.signatures.len(), 3);
    first.signed.verify_role(&next)?;
    next.signed.verify_role(&next)?;
    for (reason, retained, omitted) in [("old", &next, &first), ("new", &first, &next)] {
        let allowed: &schema::RoleKeys = retained
            .signed
            .roles
            .get(&RoleType::Root)
            .ok_or("missing root quorum")?;
        assert_eq!(allowed.threshold.get(), 2);
        let mut trial: Signed<Root> = serde_json::from_slice(&original)?;
        trial
            .signatures
            .retain(|item: &schema::Signature| -> bool { allowed.keyids.contains(&item.keyid) });
        assert_eq!(trial.signatures.len(), 2);
        retained.signed.verify_role(&trial)?;
        assert!(matches!(
            omitted.signed.verify_role(&trial),
            Err(schema::Error::SignatureThreshold {
                role: RoleType::Root,
                threshold: 2,
                valid: 1,
                ..
            })
        ));
        fs::write(&file, serde_json::to_vec(&trial)?)?;
        let state: PathBuf = work.path().join(reason);
        let denial: Error = *open(&runtime, &origin, &state, now)
            .expect_err("one root alone")
            .downcast::<Error>()?;
        assert!(matches!(
            denial,
            Error::VerifyMetadata {
                role: RoleType::Root,
                source: schema::Error::SignatureThreshold {
                    role: RoleType::Root,
                    threshold: 2,
                    valid: 1,
                    ..
                },
                ..
            }
        ));
        // No role has been committed to this cold store. The v1 trust anchor
        // lives with the caller until the root update cycle completes.
        inventory(&state, &[])?;
        fs::write(&file, &original)?;
        let healthy: Repository = open(
            &runtime,
            &origin,
            &work.path().join(format!("restored-{reason}")),
            now,
        )?;
        consume(&runtime, &healthy, &TargetName::new(NAME)?)?;
    }
    drop(runtime);
    work.close()?;
    Ok(())
}

/// Flat digest export must work independently of consistent reads. The signed
/// logical names in this upstream fixture contain explicit parent components.
/// Ordinary retrieval keeps the existing resolution. Explicit digest export refuses it.
#[test]
fn unprefixed_neighbor_and_digest_profile_are_distinct() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("upstream/tough/tests/data");
    let ordinary: PathBuf = base.join("tuf-reference-impl");
    let expiry: Timestamp = "2029-12-31T23:59:59Z".parse()?;
    let flat: Repository = runtime.block_on(
        RepositoryLoader::new(
            &fs::read(ordinary.join("metadata/1.root.json"))?,
            Url::from_directory_path(ordinary.join("metadata")).map_err(|()| "flat URL")?,
            Url::from_directory_path(ordinary.join("targets")).map_err(|()| "flat files")?,
        )
        .transport(FilesystemTransport)
        .verification_time(expiry)
        .load(),
    )?;
    assert!(!flat.root().signed.consistent_snapshot);
    let plain: TargetName = TargetName::new("file3.txt")?;
    let out: &Path = &work.path().join("output");
    fs::create_dir(out)?;
    runtime.block_on(flat.save_target(&plain, out, Prefix::Digest))?;
    let leaf: &str = "141f740f53781d1ca54b8a50af22cbf74e44c21a998fa2a8a05aaac2c002886b.file3.txt";
    inventory(out, &[leaf])?;
    assert_eq!(fs::read(out.join(leaf))?, b"This is role1's target file.");
    drop(flat);
    let safe: PathBuf = base.join("safe-target-paths");
    let repo: Repository = runtime.block_on(
        RepositoryLoader::new(
            &fs::read(safe.join("metadata/1.root.json"))?,
            Url::from_directory_path(safe.join("metadata")).map_err(|()| "upstream URL")?,
            Url::from_directory_path(safe.join("targets")).map_err(|()| "upstream files")?,
        )
        .transport(FilesystemTransport)
        .verification_time(expiry)
        .load(),
    )?;
    assert!(!repo.root().signed.consistent_snapshot);
    let resolved: TargetName = TargetName::new("foo/../bar/../baz/../data1.txt")?;
    assert_eq!(resolved.resolved(), "data1.txt");
    runtime.block_on(repo.save_target(&resolved, out, Prefix::None))?;
    assert_eq!(
        fs::read(out.join("data1.txt"))?,
        fs::read(safe.join("targets/data1.txt"))?
    );
    // This exact spelling is signed. Its resolved alias remains readable, but
    // the digest layout requires an unambiguous spelling at publication.
    assert!(repo.targets().signed.targets.contains_key(&resolved));
    let refusal: Error = runtime
        .block_on(repo.save_target(&resolved, out, Prefix::Digest))
        .expect_err("unsupported spelling was admitted");
    assert!(matches!(refusal, Error::InvalidTargetName { inner, .. }
            if inner == "unsupported digest-prefixed target path"));
    let absent: TargetName = TargetName::new("name_1/x-~/healthy.bin")?;
    let missing: Error = runtime
        .block_on(repo.save_target(&absent, out, Prefix::Digest))
        .expect_err("unlisted target");
    assert!(matches!(missing, Error::CacheTargetMissing {target_name,..} if target_name==absent));
    inventory(out, &[leaf, "data1.txt"])?;
    drop(repo);
    drop(runtime);
    work.close()?;
    Ok(())
}

/// Record dispatch before delegating, including every clone and failed open.
/// Only a fixed, finite local mirror participates. Poisoned traces fail the test.
#[derive(Clone, Debug, Default)]
struct Requests(Arc<Mutex<Vec<Url>>>);

#[tough::async_trait]
impl Transport for Requests {
    /// Preserve the file transport's exact stream and error. Never consume it here.
    async fn fetch(&self, url: Url) -> Result<TransportStream, TransportError> {
        self.0.lock().expect("request trace").push(url.clone());
        FilesystemTransport.fetch(url).await
    }
}

impl Requests {
    /// Exclude only public role requests and the known next-root probe.
    /// Every other operation, including a failed attempt or alias, must be named.
    fn deliveries(&self, origin: &Path, expected: &[Url]) -> Check {
        let base: Url = Url::from_directory_path(origin).map_err(|()| "fixture directory")?;
        let mut roles: Vec<Url> = Vec::new();
        for file in CURRENT.into_iter().chain(["3.root.json"]) {
            roles.push(base.join(file)?);
        }
        let requests: MutexGuard<'_, Vec<Url>> = self.0.lock().map_err(|_| "request trace")?;
        assert!(requests.contains(&base.join("timestamp.json")?));
        let bodies: Vec<Url> = requests
            .iter()
            .filter(|url| !roles.contains(url))
            .cloned()
            .collect();
        assert_eq!(bodies, expected);
        Ok(())
    }
}

/// Signed file facts copied while inspecting the entry, before any body read.
/// This comparison can veto a transfer. It cannot authorize installation.
#[derive(Clone, Eq, PartialEq)]
struct Preview {
    /// Exact signed key, including its original spelling.
    name: TargetName,
    /// Signed byte count for the complete file.
    length: u64,
    /// Signed SHA-256 bytes, independent of the digest-prefixed URL.
    sha256: [u8; 32],
}

/// One caller's allowance across cold readers. Zero denies that resource.
/// These are signed payload bytes, independent of metadata and wire traffic.
struct TargetBudget {
    /// Inclusive signed length allowed for any one file.
    per_file: u64,
    /// Remaining target opens, including failures.
    requests_left: u32,
    /// Remaining signed lengths, including incomplete transfers.
    bytes_left: u64,
}

impl TargetBudget {
    /// Reserve both resources before dispatch or leave both unchanged.
    /// An attempted open consumes the reservation regardless of its outcome.
    fn reserve(&mut self, length: u64) -> bool {
        if length > self.per_file {
            return false;
        }
        let Some(requests): Option<u32> = self.requests_left.checked_sub(1) else {
            return false;
        };
        let Some(bytes): Option<u64> = self.bytes_left.checked_sub(length) else {
            return false;
        };
        self.requests_left = requests;
        self.bytes_left = bytes;
        true
    }
}

/// Outcome of one confirmed attempt against the offline mirror.
enum Download {
    /// The signed facts changed. Inspect the new offer before trying again.
    Changed,
    /// The file or attempt exceeds the caller's remaining allowance.
    OverBudget,
    /// The complete target passed both stream and exact length checks.
    Verified(Vec<u8>),
}

impl Preview {
    /// Copy only the delegated file facts. No target stream survives or starts here.
    /// # Errors
    /// Refuse a missing selection or a digest outside the SHA-256 profile.
    fn inspect(repo: &Repository) -> Check<Self> {
        let name: TargetName = TargetName::new(NAME)?;
        let file: &schema::Target = repo.targets().signed.find_target(&name, false)?;
        let sha256: [u8; 32] = file.hashes.sha256[..].try_into()?;
        Ok(Self {
            name,
            length: file.length,
            sha256,
        })
    }

    /// Refresh the selection before charging the original caller. No other
    /// reader can spend from this allowance while the stream is outstanding.
    /// # Errors
    /// Preserve lookup, transport and terminal digest errors. Return bytes
    /// only after the complete verified stream also matches the exact length.
    fn download(
        self,
        runtime: &Runtime,
        origin: &Path,
        state: &Path,
        now: Timestamp,
        budget: &mut TargetBudget,
        requests: Requests,
    ) -> Check<Download> {
        let current: Repository = observe(runtime, origin, state, now, requests)?;
        let selected: Self = Self::inspect(&current)?;
        if self != selected {
            return Ok(Download::Changed);
        }
        if !budget.reserve(selected.length) {
            return Ok(Download::OverBudget);
        }
        // Tough lends an opaque stream. Finish it here with the allowance
        // still exclusively borrowed, including terminal digest verification.
        let stream = runtime
            .block_on(current.read_target(&selected.name))?
            .ok_or("missing confirmed target")?;
        let bytes: Vec<u8> = runtime.block_on(stream.into_vec())?;
        if u64::try_from(bytes.len())? != selected.length {
            return Err("incomplete confirmed target".into());
        }
        Ok(Download::Verified(bytes))
    }
}

/// Preview a live delegated file, then leave it undownloaded on a healthy mirror.
/// When transfer is requested, start a separate workflow with its own admitted
/// instant. The original verification instant belongs only to the preview workflow.
#[test]
fn preview_defers_target_access_until_a_fresh_check() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let origin: PathBuf = work.path().join("origin");
    mirror(&origin)?;
    let expiry: Timestamp = EXPIRY.parse()?;
    let before: Timestamp = expiry.checked_sub(jiff::SignedDuration::from_nanos(1))?;
    let started: Timestamp = before.checked_sub(jiff::SignedDuration::from_nanos(1))?;
    let path: PathBuf = origin.join(format!("targets/manual_repo/{DIGEST}.basic_repo.py"));
    let address: Url = Url::from_file_path(&path).map_err(|()| "published target")?;

    // Check and leave. No staging and no transfer, even one whose result is discarded.
    let preview: Requests = Requests::default();
    let worker: Repository = observe(
        &runtime,
        &origin,
        &work.path().join("check"),
        started,
        preview.clone(),
    )?;
    let selection: Preview = Preview::inspect(&worker)?;
    let digest: schema::decoded::Decoded<schema::decoded::Hex> = DIGEST.parse()?;
    assert_eq!(selection.name.raw(), NAME);
    assert_eq!(selection.length, 14_629);
    assert_eq!(&selection.sha256[..], &digest[..]);
    drop(worker);
    preview.deliveries(&origin, &[])?;

    // The bytes are still present when a new attempt reaches exact equality.
    let mut budget: TargetBudget = TargetBudget {
        per_file: 14_629,
        requests_left: 2,
        bytes_left: 43_887,
    };
    let late: Requests = Requests::default();
    let failure: Error = *selection
        .clone()
        .download(
            &runtime,
            &origin,
            &work.path().join("late"),
            expiry,
            &mut budget,
            late.clone(),
        )
        .err()
        .ok_or("expired timestamp admitted")?
        .downcast::<Error>()?;
    assert!(matches!(
        failure,
        Error::ExpiredMetadata {
            role: RoleType::Timestamp,
            ..
        }
    ));
    late.deliveries(&origin, &[])?;
    assert_eq!((budget.requests_left, budget.bytes_left), (2, 43_887));

    // Same fresh metadata and healthy file. One byte short must stop even
    // the first target request, while an exact fit can complete.
    let mut smaller: TargetBudget = TargetBudget {
        per_file: 14_628,
        requests_left: 1,
        bytes_left: 14_629,
    };
    let short: Requests = Requests::default();
    let refused: Download = selection.clone().download(
        &runtime,
        &origin,
        &work.path().join("short"),
        before,
        &mut smaller,
        short.clone(),
    )?;
    short.deliveries(&origin, &[])?;
    assert!(matches!(refused, Download::OverBudget));
    assert_eq!((smaller.requests_left, smaller.bytes_left), (1, 14_629));

    let ready: Requests = Requests::default();
    let Download::Verified(delivered): Download = selection.clone().download(
        &runtime,
        &origin,
        &work.path().join("ready"),
        before,
        &mut budget,
        ready.clone(),
    )?
    else {
        return Err("unchanged preview refused".into());
    };
    assert_eq!(delivered.as_slice(), TARGET);
    ready.deliveries(&origin, std::slice::from_ref(&address))?;
    assert_eq!((budget.requests_left, budget.bytes_left), (1, 29_258));

    // An exact signed description is necessary for transfer. It cannot vouch
    // for the mirror's last byte until the verified stream completes.
    let tampered: Requests = Requests::default();
    let mut edited: Vec<u8> = TARGET.to_vec();
    assert_eq!(edited.pop(), Some(b'\n'));
    edited.push(b'!');
    fs::write(&path, edited)?;
    let mismatch: Error = *selection
        .clone()
        .download(
            &runtime,
            &origin,
            &work.path().join("edited"),
            before,
            &mut budget,
            tampered.clone(),
        )
        .err()
        .ok_or("changed body admitted")?
        .downcast::<Error>()?;
    changed(&mismatch, &address)?;
    drop(runtime);
    assert_eq!((budget.requests_left, budget.bytes_left), (0, 14_629));

    // A new reader and healthy bytes cannot restore the spent request.
    fs::write(&path, TARGET)?;
    let drained: Requests = Requests::default();
    let blocked: Download = selection.download(
        &self::runtime()?,
        &origin,
        &work.path().join("restored"),
        before,
        &mut budget,
        drained.clone(),
    )?;
    drained.deliveries(&origin, &[])?;
    assert!(matches!(blocked, Download::OverBudget));
    assert_eq!((budget.requests_left, budget.bytes_left), (0, 14_629));
    // Reconcile after retirement to include traffic from every late clone.
    preview.deliveries(&origin, &[])?;
    late.deliveries(&origin, &[])?;
    short.deliveries(&origin, &[])?;
    ready.deliveries(&origin, std::slice::from_ref(&address))?;
    tampered.deliveries(&origin, std::slice::from_ref(&address))?;
    work.close()?;
    Ok(())
}

/// Lose one open, then retry from new runtimes against the repaired mirror.
/// The last request fits at equality and cannot start one signed byte short.
#[test]
fn cold_transfers_retain_the_original_signed_byte_budget() -> Check {
    let now: Timestamp = "2026-12-30T19:00:00Z".parse()?;
    let balances: [(u64, u64, u64); 2] = [(43_886, 29_257, 14_628), (43_887, 29_258, 14_629)];
    for (initial, after_miss, after_success) in balances {
        let work: TempDir = TempDir::new()?;
        let origin: PathBuf = work.path().join("origin");
        mirror(&origin)?;
        let path: PathBuf = origin.join(format!("targets/manual_repo/{DIGEST}.basic_repo.py"));
        let address: Url = Url::from_file_path(&path).map_err(|()| "published target")?;
        let mut budget: TargetBudget = TargetBudget {
            per_file: 14_630,
            requests_left: 3,
            bytes_left: initial,
        };
        let preview: Requests = Requests::default();
        let choice: Preview = Preview::inspect(&observe(
            &runtime()?,
            &origin,
            &work.path().join("preview"),
            now,
            preview.clone(),
        )?)?;
        preview.deliveries(&origin, &[])?;

        // Only the preview and allowance survive each fresh runtime and reader.
        let attempt =
            |state: &str, trace: &Requests, funds: &mut TargetBudget| -> Check<Download> {
                choice.clone().download(
                    &runtime()?,
                    &origin,
                    &work.path().join(state),
                    now,
                    funds,
                    trace.clone(),
                )
            };
        // The transport never returns a stream for the first attempt.
        fs::remove_file(&path)?;
        let absent: Requests = Requests::default();
        let failure: Error = *attempt("missing", &absent, &mut budget)
            .err()
            .ok_or("missing target admitted")?
            .downcast::<Error>()?;
        absent.deliveries(&origin, std::slice::from_ref(&address))?;
        missing(&failure, &address)?;
        assert_eq!((budget.requests_left, budget.bytes_left), (2, after_miss));

        fs::write(&path, TARGET)?;
        let repaired: Requests = Requests::default();
        let retry: Download = attempt("repaired", &repaired, &mut budget)?;
        let Download::Verified(first): Download = retry else {
            return Err("funded retry refused".into());
        };
        repaired.deliveries(&origin, std::slice::from_ref(&address))?;
        assert_eq!(first.as_slice(), TARGET);
        assert_eq!(
            (budget.requests_left, budget.bytes_left),
            (1, after_success)
        );

        let last: Requests = Requests::default();
        let result: Download = attempt("last", &last, &mut budget)?;
        if after_success == 14_628 {
            last.deliveries(&origin, &[])?;
            assert!(matches!(result, Download::OverBudget));
            assert_eq!((budget.requests_left, budget.bytes_left), (1, 14_628));
        } else {
            last.deliveries(&origin, std::slice::from_ref(&address))?;
            let Download::Verified(second): Download = result else {
                return Err("exact retry refused".into());
            };
            assert_eq!(second.as_slice(), TARGET);
            assert_eq!((budget.requests_left, budget.bytes_left), (0, 0));
        }
        work.close()?;
    }
    Ok(())
}

/// Vary the earlier selection, never the currently signed mirror. The original
/// and the next attempt must use distinct metadata and capture lifetimes.
#[test]
fn changed_file_requires_another_preview_before_dispatch() -> Check {
    let runtime: Runtime = runtime()?;
    let work: TempDir = TempDir::new()?;
    let origin: PathBuf = work.path().join("origin");
    mirror(&origin)?;
    let expiry: Timestamp = EXPIRY.parse()?;
    let fresh: Timestamp = expiry.checked_sub(jiff::SignedDuration::from_nanos(1))?;
    let earlier: Timestamp = fresh.checked_sub(jiff::SignedDuration::from_nanos(1))?;
    let preview: Requests = Requests::default();
    let source: Repository = observe(
        &runtime,
        &origin,
        &work.path().join("preview"),
        earlier,
        preview.clone(),
    )?;
    let original: Preview = Preview::inspect(&source)?;
    drop(source);
    preview.deliveries(&origin, &[])?;

    // The same spelling with the same size and only the last digest byte different
    // is a different selection, even with a perfectly healthy file available.
    let mut different: [u8; 32] = original.sha256;
    different[31] ^= 1;
    let alias: TargetName = TargetName::new("manual_repo/./basic_repo.py")?;
    assert_ne!(alias.raw(), original.name.raw());
    assert_eq!(alias.resolved(), original.name.resolved());
    let wrong: [(&str, Preview); 4] = [
        (
            "hash",
            Preview {
                sha256: different,
                ..original.clone()
            },
        ),
        (
            "alias",
            Preview {
                name: alias,
                ..original.clone()
            },
        ),
        (
            "short",
            Preview {
                length: 14_628,
                ..original.clone()
            },
        ),
        (
            "long",
            Preview {
                length: 14_630,
                ..original
            },
        ),
    ];
    let records: [Requests; 4] =
        std::array::from_fn(|_: usize| -> Requests { Requests::default() });
    let mut budget: TargetBudget = TargetBudget {
        per_file: 14_630,
        requests_left: 1,
        bytes_left: 14_630,
    };
    for ((kind, prior), requests) in wrong.into_iter().zip(&records) {
        let delivered: Download = prior.download(
            &runtime,
            &origin,
            &work.path().join(kind),
            fresh,
            &mut budget,
            requests.clone(),
        )?;
        requests.deliveries(&origin, &[])?;
        assert!(matches!(delivered, Download::Changed), "{kind}");
        assert_eq!((budget.requests_left, budget.bytes_left), (1, 14_630));
    }
    drop(runtime);
    preview.deliveries(&origin, &[])?;
    for requests in records {
        requests.deliveries(&origin, &[])?;
    }
    work.close()?;
    Ok(())
}
