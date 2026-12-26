// SPDX-License-Identifier: GPL-2.0-only
//! Offline public-client controls against the pinned Tough test repositories.

#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use futures::StreamExt;
    use jiff::Timestamp;
    use std::error::Error as StdError;
    use std::fs;
    use std::num::NonZeroU64;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;
    use tokio::runtime::{Builder, Runtime};
    use tough::error::Error;
    use tough::schema::{
        self, Delegations, PathHashPrefix, PathSet, RoleType, Root, Signed, Targets,
    };
    use tough::{FilesystemTransport, IntoVec, Prefix, Repository, RepositoryLoader, TargetName};
    use url::Url;

    /// Propagate setup and unexpected failures. Expected refusals use concrete variants.
    type Check<T = ()> = Result<T, Box<dyn StdError>>;

    /// Frozen upstream test data. All writable state belongs to each test's temporary tree.
    const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/upstream/tough/tests/data");

    /// The reference repository's roles expire together at midnight UTC.
    const BEFORE: &str = "2029-12-31T23:59:59.999999999Z";

    /// Drive serial local file operations to completion on a test-owned runtime.
    fn runtime() -> std::io::Result<Runtime> {
        Builder::new_current_thread()
            .max_blocking_threads(1)
            .build()
    }

    /// Load a pinned local root with the supplied UTC instant and private metadata cache.
    /// Reject setup errors separately from the client's role-specific load result.
    fn loader<'a>(
        root: &'a impl AsRef<[u8]>,
        metadata: &Path,
        targets: &Path,
        state: &Path,
        at: &str,
    ) -> Check<RepositoryLoader<'a>> {
        let metadata_url: Url = Url::from_directory_path(metadata).map_err(|()| "metadata URL")?;
        let targets_url: Url = Url::from_directory_path(targets).map_err(|()| "targets URL")?;
        let instant: Timestamp = at.parse()?;
        Ok(RepositoryLoader::new(root, metadata_url, targets_url)
            .transport(FilesystemTransport)
            .datastore(state)
            .verification_time(instant))
    }

    /// Require the specific target integrity failure inside Tough's stream adapter.
    fn assert_integrity_refusal(failure: &Error, overlong: bool) {
        let Error::Transport { source, .. } = failure else {
            panic!("expected a target transport error");
        };
        let cause: &Error = source
            .source()
            .and_then(|error| error.downcast_ref::<Error>())
            .expect("typed integrity error");
        if overlong {
            assert!(matches!(cause, Error::MaxSizeExceeded { .. }));
        } else {
            assert!(matches!(cause, Error::HashMismatch { .. }));
        }
    }

    /// The reference RSA root authenticates Ed25519 metadata including role1's file3.txt.
    /// Only completed, admitted reads may lead to successful publication.
    #[test]
    fn verified_targets_require_successful_stream_completion() -> Check {
        const GOOD: &[u8; 31] = b"This is an example target file.";
        const CHANGED: &[u8; 31] = b"this is an example target file.";
        const SHORT: &[u8; 30] = b"This is an example target file";

        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl");
        let metadata: PathBuf = fixture.join("metadata");
        let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
        let state: PathBuf = work.path().join("state");
        let targets: PathBuf = work.path().join("targets");
        let output: PathBuf = work.path().join("output");
        for path in [&state, &targets, &output] {
            fs::create_dir(path)?;
        }
        let name: TargetName = TargetName::new("file1.txt")?;
        let delegated: TargetName = TargetName::new("file3.txt")?;
        for target in [&name, &delegated] {
            let file: &str = target.resolved();
            fs::copy(fixture.join("targets").join(file), targets.join(file))?;
        }

        let repo: Repository =
            rt.block_on(loader(&root, &metadata, &targets, &state, BEFORE)?.load())?;
        for (target, expected) in [
            (&name, GOOD.as_slice()),
            (&delegated, b"This is role1's target file.".as_slice()),
        ] {
            let stream = rt
                .block_on(repo.read_target(target))?
                .ok_or("target absent")?;
            assert_eq!(rt.block_on(stream.into_vec())?, expected);
        }
        assert!(repo.delegated_role("role1").is_some());
        assert!(!repo.targets().signed.targets.contains_key(&delegated));
        let target_file: PathBuf = targets.join("file1.txt");
        for body in [CHANGED.as_slice(), SHORT.as_slice()] {
            fs::write(&target_file, body)?;
            // The public API returns an opaque stream of repository results.
            let mut stream = rt
                .block_on(repo.read_target(&name))?
                .ok_or("target absent")?;
            let mut received: Vec<u8> = Vec::new();
            let refusal: Error = loop {
                match rt.block_on(stream.next()) {
                    Some(Ok(chunk)) => received.extend_from_slice(&chunk),
                    Some(Err(error)) => break error,
                    None => return Err("unverified bytes reached successful EOF".into()),
                }
            };
            assert_eq!(received, body);
            assert_integrity_refusal(&refusal, false);
            let failure: Error = rt
                .block_on(repo.save_target(&name, &output, Prefix::None))
                .expect_err("invalid target saved");
            assert_integrity_refusal(&failure, false);
            assert!(fs::read_dir(&output)?.next().is_none());
        }

        fs::write(&target_file, b"This is an example target file.!")?;
        let too_long: Error = rt
            .block_on(repo.save_target(&name, &output, Prefix::None))
            .expect_err("oversized target saved");
        assert_integrity_refusal(&too_long, true);
        assert!(fs::read_dir(&output)?.next().is_none());

        fs::write(target_file, GOOD)?;
        rt.block_on(repo.save_target(&name, &output, Prefix::None))?;
        assert_eq!(fs::read(output.join("file1.txt"))?, GOOD);
        assert!(!state.join("latest_known_time.json").try_exists()?);
        drop(repo);
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// Cross the preview → local verification boundary using only the cache files.
    /// Submitting valid bytes once gives the writer no vote on expiry or a later read.
    #[test]
    fn maintenance_reauthenticates_the_delegated_file_after_preview() -> Check {
        const EXPECTED: &[u8; 28] = b"This is role1's target file.";
        const REPLACED: &[u8; 28] = b"this is role1's target file.";
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl");
        let source: PathBuf = fixture.join("metadata");
        let root: Vec<u8> = fs::read(source.join("1.root.json"))?;
        let preview: PathBuf = work.path().join("worker");
        let maintenance: PathBuf = work.path().join("maintenance");
        let metadata: PathBuf = work.path().join("metadata");
        let targets: PathBuf = work.path().join("targets");
        let output: PathBuf = work.path().join("output");
        for directory in [&preview, &maintenance, &output] {
            fs::create_dir(directory)?;
        }

        let name: TargetName = TargetName::new("file3.txt")?;
        let worker: Repository = rt
            .block_on(loader(&root, &source, &fixture.join("targets"), &preview, BEFORE)?.load())?;
        rt.block_on(worker.cache(&metadata, &targets, Some(&[name.resolved()]), false))?;
        drop(worker);
        let staged: PathBuf = targets.join(name.resolved());
        assert_eq!(fs::read(&staged)?, EXPECTED);

        // Start the second workflow with its own anchor, state and instant.
        let expired: Error = rt
            .block_on(
                loader(
                    &root,
                    &metadata,
                    &targets,
                    &maintenance,
                    "2030-01-01T00:00:00Z",
                )?
                .load(),
            )
            .expect_err("worker freshness reused");
        assert!(matches!(
            expired,
            Error::ExpiredMetadata {
                role: RoleType::Root,
                ..
            }
        ));
        assert!(fs::read_dir(&output)?.next().is_none());

        // A staged role is still untrusted. A changed version must fail on
        // the worker-to-maintenance path even without a previous local floor.
        let timestamp_path: PathBuf = metadata.join("timestamp.json");
        let original: Vec<u8> = fs::read(&timestamp_path)?;
        let mut timestamp: Signed<schema::Timestamp> = serde_json::from_slice(&original)?;
        assert_eq!(timestamp.signed.version.get(), 1);
        timestamp.signed.version = NonZeroU64::new(2).ok_or("invalid test version")?;
        fs::write(&timestamp_path, serde_json::to_vec(&timestamp)?)?;
        let crossed: Error = rt
            .block_on(loader(&root, &metadata, &targets, &maintenance, BEFORE)?.load())
            .expect_err("unauthenticated timestamp accepted");
        assert!(matches!(
            crossed,
            Error::VerifyMetadata {
                role: RoleType::Timestamp,
                source: schema::Error::SignatureThreshold { valid: 0, .. },
                ..
            }
        ));
        assert!(!maintenance.join("timestamp.json").try_exists()?);
        assert!(fs::read_dir(&output)?.next().is_none());
        fs::write(timestamp_path, original)?;

        // A distinct valid observation permits a fresh workflow. Even a swap
        // after role admission must fail at the destination before publication.
        let verifier: Repository = rt.block_on(
            loader(
                &root,
                &metadata,
                &targets,
                &maintenance,
                "2029-12-31T23:59:59.999999998Z",
            )?
            .load(),
        )?;
        assert!(verifier.delegated_role("role1").is_some());
        fs::write(&staged, REPLACED)?;
        let refusal: Error = rt
            .block_on(verifier.save_target(&name, &output, Prefix::None))
            .expect_err("untrusted replacement published");
        assert_integrity_refusal(&refusal, false);
        assert!(fs::read_dir(&output)?.next().is_none());
        fs::write(staged, EXPECTED)?;
        rt.block_on(verifier.save_target(&name, &output, Prefix::None))?;
        assert_eq!(fs::read(output.join("file3.txt"))?, EXPECTED);
        drop(verifier);
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// Challenge root and timestamp expiry independently with a one-nanosecond neighbor.
    #[test]
    fn supplied_time_must_precede_each_expiry() -> Check {
        let rt: Runtime = runtime()?;
        for (fixture, before, expiry, role) in [
            (
                "tuf-reference-impl",
                BEFORE,
                "2030-01-01T00:00:00Z",
                RoleType::Root,
            ),
            (
                "expired-repository",
                "1998-12-31T23:59:59.999999999Z",
                "1999-01-01T00:00:00Z",
                RoleType::Timestamp,
            ),
        ] {
            let work: TempDir = TempDir::new()?;
            let metadata: PathBuf = Path::new(DATA).join(fixture).join("metadata");
            let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
            let state: &Path = work.path();
            let floor: PathBuf = state.join("latest_known_time.json");
            let marker: &[u8] = br#""9999-01-01T00:00:00Z""#;
            fs::write(&floor, marker)?;
            let repo: Repository =
                rt.block_on(loader(&root, &metadata, state, state, before)?.load())?;
            assert_eq!(repo.root().signed.version.get(), 1);
            drop(repo);
            let refusal: Error = rt
                .block_on(loader(&root, &metadata, state, state, expiry)?.load())
                .expect_err("expiry equality was accepted");
            assert!(
                matches!(refusal, Error::ExpiredMetadata { role: actual, .. } if actual == role)
            );
            assert_eq!(fs::read(floor)?, marker);
            work.close()?;
        }
        Ok(())
    }

    /// A plausible later version with the original Ed25519 signature must fail
    /// at metadata authentication and leave the admitted timestamp untouched.
    #[test]
    fn refused_timestamp_preserves_the_last_admitted_version() -> Check {
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let state: PathBuf = work.path().join("state");
        let metadata: PathBuf = work.path().join("metadata");
        fs::create_dir(&state)?;
        fs::create_dir(&metadata)?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl/metadata");
        let root: Vec<u8> = fs::read(fixture.join("1.root.json"))?;
        let repo: Repository =
            rt.block_on(loader(&root, &fixture, &state, &state, BEFORE)?.load())?;
        let stored: PathBuf = state.join("timestamp.json");
        let admitted: Vec<u8> = fs::read(&stored)?;
        let mut timestamp: Signed<schema::Timestamp> = repo.timestamp().clone();
        assert_eq!(timestamp.signed.version.get(), 1);
        drop(repo);
        timestamp.signed.version = NonZeroU64::new(2).ok_or("invalid test version")?;
        fs::write(
            metadata.join("timestamp.json"),
            serde_json::to_vec(&timestamp)?,
        )?;
        let refusal: Error = rt
            .block_on(loader(&root, &metadata, &state, &state, BEFORE)?.load())
            .expect_err("unauthenticated timestamp accepted");
        assert!(matches!(
            refusal,
            Error::VerifyMetadata {
                role: RoleType::Timestamp,
                source: schema::Error::SignatureThreshold { valid: 0, .. },
                ..
            }
        ));
        assert_eq!(fs::read(stored)?, admitted);
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// Test only the in-memory selector after authentication. The signed fixture
    /// delegates file3.txt literally; an independent SHA-256 of that exact name
    /// starts with 4532257a. Change the rule alone, keeping the loaded child.
    #[test]
    fn prefix_selection_filters_real_delegated_targets() -> Check {
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl");
        let metadata: PathBuf = fixture.join("metadata");
        let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
        let repo: Repository = rt.block_on(
            loader(
                &root,
                &metadata,
                &fixture.join("targets"),
                work.path(),
                BEFORE,
            )?
            .load(),
        )?;
        let name: TargetName = TargetName::new("file3.txt")?;
        let mut targets: Targets = repo.targets().signed.clone();
        assert!(!targets.targets.contains_key(&name));
        for prefix in ["4532257a", "4532257b", "4532257a"] {
            targets.delegated_role_mut("role1")?.paths =
                PathSet::PathHashPrefixes(vec![PathHashPrefix::new(prefix)?]);
            let delegation: &Delegations =
                targets.delegations.as_ref().ok_or("role list absent")?;
            if prefix == "4532257a" {
                assert!(delegation.target_is_delegated(&name));
                assert_eq!(targets.find_target(&name, false)?.length, 28);
            } else {
                assert!(!delegation.target_is_delegated(&name));
                assert!(matches!(
                    targets.find_target(&name, false),
                    Err(schema::Error::TargetNotFound { name: missing }) if missing == name
                ));
            }
        }
        drop(repo);
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// Exercise published legacy refusals through the role consumer. The
    /// duplicate controls must fail at identity even with distinct signatures.
    #[test]
    fn refused_root_votes_do_not_meet_the_role_threshold() -> Check {
        for fixture in [
            "no-root-json-signatures",
            "invalid-root-json-signature",
            "mismatched-root-json-keyids",
            "duplicate-sigs",
            "duplicate-sig-keys",
        ] {
            let bytes: Vec<u8> = fs::read(Path::new(DATA).join(fixture).join("root.json"))?;
            let candidate: Signed<Root> = serde_json::from_slice(&bytes)?;
            let error: schema::Error = candidate
                .signed
                .verify_role(&candidate)
                .expect_err("invalid threshold accepted");
            if fixture.starts_with("duplicate-") {
                assert!(
                    matches!(error, schema::Error::DuplicateKeyId { .. }),
                    "{fixture}"
                );
            } else {
                assert!(
                    matches!(
                        error,
                        schema::Error::SignatureThreshold {
                            role: RoleType::Root,
                            valid: 0,
                            ..
                        }
                    ),
                    "{fixture}"
                );
            }
        }
        let repeated: Vec<u8> = fs::read(Path::new(DATA).join("duplicate-keyid/root.json"))?;
        let duplicate: serde_json::Error = serde_json::from_slice::<Signed<Root>>(&repeated)
            .expect_err("duplicate key in trusted map");
        assert!(duplicate.to_string().contains("Duplicate key ID:"));

        let text: String = fs::read_to_string(Path::new(DATA).join("simple-rsa/root.json"))?;
        let healthy: Signed<Root> = serde_json::from_str(&text)?;
        healthy.signed.verify_role(&healthy)?;
        let id: &str = "8ec3a843a0f9328c863cac4046ab1cacbbc67888476ac7acf73d9bcd9a223ada";
        assert_eq!(id.len(), 64);
        let wrong: String = "0".repeat(64);
        assert_ne!(id, wrong);
        let crossed: String = text.replace(id, &wrong);
        assert_ne!(crossed, text);
        let mismatch: serde_json::Error =
            serde_json::from_str::<Signed<Root>>(&crossed).expect_err("wrong declared key ID");
        assert!(
            mismatch
                .to_string()
                .contains(&format!("Invalid key ID {wrong}: calculated {id}"))
        );
        Ok(())
    }

    /// Check role signatures directly, independent of historical fixture expiry.
    /// Changing a signed version preserves schema shape and invalidates the threshold.
    #[test]
    fn signed_roots_require_the_original_metadata() -> Check {
        for fixture in [
            "simple-rsa",
            "hex-encoded-ecdsa-sig-keys",
            "pem-encoded-ecdsa-sig-keys",
            "ecdsa-new-type-sig-keys",
        ] {
            let bytes: Vec<u8> = fs::read(Path::new(DATA).join(fixture).join("root.json"))?;
            let mut root: Signed<Root> = serde_json::from_slice(&bytes)?;
            root.signed.verify_role(&root)?;
            for (declared, key) in &root.signed.keys {
                assert_eq!(&key.key_id()?, declared);
            }
            root.signed.version = NonZeroU64::new(10).ok_or("invalid test version")?;
            assert!(matches!(
                root.signed.verify_role(&root),
                Err(schema::Error::SignatureThreshold {
                    role: RoleType::Root,
                    valid: 0,
                    ..
                })
            ));
        }
        Ok(())
    }

    /// Exercise restart from an actual admitted role. Only the retained record
    /// changes. A valid download must not convert damage into first use.
    fn reopen_with_damaged_history(role: RoleType, forged: bool) -> Check {
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl");
        let metadata: PathBuf = fixture.join("metadata");
        let targets: PathBuf = fixture.join("targets");
        let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
        let state: &Path = work.path();
        let repo: Repository =
            rt.block_on(loader(&root, &metadata, &targets, state, BEFORE)?.load())?;
        let file: PathBuf = state.join(format!("{role}.json"));
        let healthy: Vec<u8> = fs::read(&file)?;
        let damage: Vec<u8> = if forged {
            let claim: NonZeroU64 = NonZeroU64::new(2).ok_or("bad neighbor")?;
            match role {
                RoleType::Timestamp => {
                    let mut previous: Signed<schema::Timestamp> = repo.timestamp().clone();
                    assert_eq!(previous.signed.version.get(), 1);
                    previous.signed.version = claim;
                    serde_json::to_vec(&previous)?
                }
                RoleType::Snapshot => {
                    let mut previous: Signed<schema::Snapshot> = repo.snapshot().clone();
                    assert_eq!(previous.signed.version.get(), 1);
                    previous.signed.version = claim;
                    serde_json::to_vec(&previous)?
                }
                _ => return Err("unexpected local role".into()),
            }
        } else {
            b"{".to_vec()
        };
        drop(repo);
        assert_ne!(healthy, damage);
        fs::write(&file, &damage)?;
        // The second step may fail after the first was committed. An extra
        // LF marks the saved copy without disturbing authentication.
        let earlier: PathBuf = state.join("timestamp.json");
        let mut decorated: Vec<u8> = fs::read(&earlier)?;
        decorated.push(b'\n');
        for _ in 0..2 {
            if role == RoleType::Snapshot {
                fs::write(&earlier, &decorated)?;
            }
            let restart: Result<Repository, Error> =
                rt.block_on(loader(&root, &metadata, &targets, state, BEFORE)?.load());
            let same_bytes: bool = fs::read(&file)? == damage;
            if role == RoleType::Snapshot {
                assert_ne!(
                    fs::read(&earlier)?,
                    decorated,
                    "earlier timestamp not committed"
                );
            }
            let refusal: Error = restart.err().ok_or("retained role silently replaced")?;
            assert!(same_bytes, "refusal discarded retained {role}");
            if forged {
                assert!(matches!(
                    refusal,
                    Error::VerifyMetadata {
                        role: observed,
                        source: schema::Error::SignatureThreshold { valid: 0, .. },
                        ..
                    } if observed == role
                ));
            } else {
                assert!(
                    matches!(refusal, Error::ParseMetadata { role: observed, .. } if observed == role)
                );
            }
        }

        // The fixture owner returns exactly the authenticated baseline.
        fs::write(&file, &healthy)?;
        let good: Repository =
            rt.block_on(loader(&root, &metadata, &targets, state, BEFORE)?.load())?;
        assert_eq!(
            fs::read(&file)?,
            fs::read(metadata.join(format!("{role}.json")))?
        );
        let delegated: TargetName = TargetName::new("file3.txt")?;
        let stream = rt
            .block_on(good.read_target(&delegated))?
            .ok_or("missing delegation on restart")?;
        assert_eq!(
            rt.block_on(stream.into_vec())?,
            b"This is role1's target file."
        );
        drop(good);
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// Reject truncated timestamp state at the parser.
    #[test]
    fn present_timestamp_must_decode_before_refresh() -> Check {
        reopen_with_damaged_history(RoleType::Timestamp, false)
    }

    /// Refuse parseable timestamp state with no authorized signature.
    #[test]
    fn present_timestamp_must_verify_before_refresh() -> Check {
        reopen_with_damaged_history(RoleType::Timestamp, true)
    }

    /// Reject truncated snapshot state even after timestamp admission.
    #[test]
    fn present_snapshot_must_decode_before_refresh() -> Check {
        reopen_with_damaged_history(RoleType::Snapshot, false)
    }

    /// Refuse parseable snapshot state with no authorized signature.
    #[test]
    fn present_snapshot_must_verify_before_refresh() -> Check {
        reopen_with_damaged_history(RoleType::Snapshot, true)
    }

    /// Exercise each store cap on the read path. Trailing whitespace retains
    /// the authenticated statement. Size alone changes by one byte.
    #[test]
    fn saved_roles_respect_inclusive_local_limits() -> Check {
        const CAP: usize = 4096;
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let metadata: PathBuf = Path::new(DATA).join("tuf-reference-impl/metadata");
        let root: Vec<u8> = fs::read(metadata.join("1.root.json"))?;
        let state: &Path = work.path();
        let bound: u64 = u64::try_from(CAP)?;
        rt.block_on(loader(&root, &metadata, state, state, BEFORE)?.load())?;
        for role in [RoleType::Timestamp, RoleType::Snapshot] {
            let limits: tough::Limits = tough::Limits {
                max_timestamp_size: if role == RoleType::Timestamp {
                    bound
                } else {
                    bound * 2
                },
                max_snapshot_size: if role == RoleType::Snapshot {
                    bound
                } else {
                    bound * 2
                },
                ..tough::Limits::default()
            };
            let path: PathBuf = state.join(format!("{role}.json"));
            let healthy: Vec<u8> = fs::read(&path)?;
            assert!(healthy.len() < CAP);
            let mut retained: Vec<u8> = healthy.clone();
            retained.resize(CAP, b' ');
            fs::write(&path, &retained)?;
            rt.block_on(
                loader(&root, &metadata, state, state, BEFORE)?
                    .limits(limits)
                    .load(),
            )?;
            assert!(fs::read(&path)?.len() < CAP);

            retained.push(b' ');
            fs::write(&path, &retained)?;
            let err: Error = rt
                .block_on(
                    loader(&root, &metadata, state, state, BEFORE)?
                        .limits(limits)
                        .load(),
                )
                .err()
                .ok_or("oversize history accepted")?;
            assert!(
                matches!(err,Error::MaxSizeExceeded { max_size, specifier: "retained metadata", .. } if max_size == bound)
            );
            assert_eq!(fs::read(&path)?, retained);
            fs::write(&path, &healthy)?;
            rt.block_on(
                loader(&root, &metadata, state, state, BEFORE)?
                    .limits(limits)
                    .load(),
            )?;
        }
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// An authenticated key rotation can discard the old roles. Interrupt
    /// the download after the reset to observe removal before replacement.
    #[test]
    fn role_rotation_removes_old_floors_before_restart() -> Check {
        const POINT: &str = "2026-11-29T00:00:00Z";
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("rotated-root");
        let root: Vec<u8> = fs::read(fixture.join("1.root.json"))?;
        let next: Vec<u8> = fs::read(fixture.join("2.root.json"))?;
        let state: PathBuf = work.path().join("state");
        let mirror: PathBuf = work.path().join("mirror");
        fs::create_dir(&state)?;
        fs::create_dir(&mirror)?;
        let stamp: PathBuf = state.join("timestamp.json");
        let snap: PathBuf = state.join("snapshot.json");
        fs::write(&stamp, b"{")?;
        fs::write(&snap, b"{")?;
        fs::write(mirror.join("2.root.json"), &next)?;
        fs::write(mirror.join("timestamp.json"), b"{")?;
        let stop: Error = rt
            .block_on(loader(&root, &mirror, &fixture, &state, POINT)?.load())
            .err()
            .ok_or("corrupt incoming timestamp admitted")?;
        assert!(matches!(
            stop,
            Error::ParseMetadata {
                role: RoleType::Timestamp,
                ..
            }
        ));
        assert!(!stamp.try_exists()? && !snap.try_exists()?);
        let actual: Signed<Root> = serde_json::from_slice(&fs::read(state.join("root.json"))?)?;
        assert_eq!(actual, serde_json::from_slice(&next)?);

        // Resume with the independently pinned successor, not an old anchor.
        let good: Repository =
            rt.block_on(loader(&next, &fixture, &fixture, &state, POINT)?.load())?;
        assert_eq!(good.root().signed.version.get(), 2);
        assert_eq!(good.timestamp().signed.version.get(), 1);
        assert_eq!(good.snapshot().signed.version.get(), 1);
        drop(good);
        assert!(stamp.is_file() && snap.is_file());
        fs::write(&snap, b"{")?;
        let refusal: Error = rt
            .block_on(loader(&next, &fixture, &fixture, &state, POINT)?.load())
            .err()
            .ok_or("unchanged anchor reset history again")?;
        assert!(matches!(
            refusal,
            Error::ParseMetadata {
                role: RoleType::Snapshot,
                ..
            }
        ));
        assert_eq!(fs::read(&snap)?, b"{");
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// A signed length must fit the local limit. Prove refusal comes before
    /// any transport access to the snapshot by withholding that file.
    #[test]
    fn unretainable_snapshot_keeps_the_admitted_timestamp_only() -> Check {
        let rt: Runtime = runtime()?;
        let state: TempDir = TempDir::new()?;
        let fixture: PathBuf = Path::new(DATA).join("tuf-reference-impl/metadata");
        let metadata: PathBuf = state.path().join("metadata");
        fs::create_dir(&metadata)?;
        for fixed in ["1.root.json", "timestamp.json"] {
            fs::copy(fixture.join(fixed), metadata.join(fixed))?;
        }
        let root: Vec<u8> = fs::read(fixture.join("1.root.json"))?;
        let limits: tough::Limits = tough::Limits {
            max_snapshot_size: 1,
            ..tough::Limits::default()
        };
        let refusal: Error = rt
            .block_on(
                loader(&root, &metadata, state.path(), state.path(), BEFORE)?
                    .limits(limits)
                    .load(),
            )
            .err()
            .ok_or("oversize snapshot persisted")?;
        assert!(matches!(
            refusal,
            Error::MaxSizeExceeded {
                max_size: 1,
                specifier: "max_snapshot_size argument",
                ..
            }
        ));
        assert!(state.path().join("timestamp.json").is_file());
        assert!(!state.path().join("snapshot.json").try_exists()?);
        assert!(!state.path().join("targets.json").try_exists()?);
        let retry: Repository =
            rt.block_on(loader(&root, &fixture, state.path(), state.path(), BEFORE)?.load())?;
        assert_eq!(retry.snapshot().signed.version.get(), 1);
        drop(retry);
        drop(rt);
        state.close()?;
        Ok(())
    }

    /// Reject ambiguous role records on restart and at the download boundary.
    /// Require the same signed bytes to work after restoring the fixture.
    #[test]
    fn timestamp_preserves_wire_shape_on_both_inputs() -> Check {
        let rt: Runtime = runtime()?;
        let work: TempDir = TempDir::new()?;
        let fixtures: PathBuf = Path::new(DATA).join("tuf-reference-impl/metadata");
        let metadata: PathBuf = work.path().join("repository");
        let state: PathBuf = work.path().join("state");
        fs::create_dir(&metadata)?;
        fs::create_dir(&state)?;
        for entry in fs::read_dir(&fixtures)? {
            let resource: fs::DirEntry = entry?;
            fs::copy(resource.path(), metadata.join(resource.file_name()))?;
        }
        let root: Vec<u8> = fs::read(fixtures.join("1.root.json"))?;
        let source: PathBuf = metadata.join("timestamp.json");
        let saved: PathBuf = state.join("timestamp.json");
        let clean: String = fs::read_to_string(&source)?;
        let admitted: Repository =
            rt.block_on(loader(&root, &metadata, &state, &state, BEFORE)?.load())?;
        let body: String = serde_json::to_string(&admitted.timestamp().signed)?;
        let votes: String = serde_json::to_string(&admitted.timestamp().signatures)?;
        let healthy: Vec<u8> = fs::read(&saved)?;
        assert_eq!(healthy, clean.as_bytes());
        let snapshot: Vec<u8> = fs::read(state.join("snapshot.json"))?;
        drop(admitted);
        let duplicate: String = clean.replacen(
            r#""snapshot.json":"#,
            r#""\u0073napshot.json":{"version":9},"snapshot.json":"#,
            1,
        );
        assert_ne!(duplicate, clean);
        let extra_vote: String =
            clean.replacen(r#""keyid":"#, r#""comment":"outside","keyid":"#, 1);
        assert_ne!(extra_vote, clean);
        let malformed: [String; 5] = [
            format!("[{body},{votes}]"),
            duplicate,
            extra_vote,
            format!(r#"{{"signed":{body},"signatures":{votes},"unowned":true}}"#),
            format!(r#"{{"signed":{body},"signatures":[[0,0]]}}"#),
        ];
        let mut failures: Vec<(usize, bool)> = Vec::new();
        for (index, bad) in malformed.iter().enumerate() {
            for path in [&saved, &source] {
                fs::write(path, bad.as_bytes())?;
                let result: Result<Repository, Error> =
                    rt.block_on(loader(&root, &metadata, &state, &state, BEFORE)?.load());
                if matches!(
                    result,
                    Err(Error::ParseMetadata {
                        role: RoleType::Timestamp,
                        ..
                    })
                ) {
                    assert_eq!(fs::read(path)?, bad.as_bytes());
                    if path == &source {
                        assert_eq!(fs::read(&saved)?, healthy);
                    }
                    assert_eq!(fs::read(state.join("snapshot.json"))?, snapshot);
                } else {
                    failures.push((index, path == &source));
                }
                fs::write(
                    path,
                    if path == &source {
                        clean.as_bytes()
                    } else {
                        healthy.as_slice()
                    },
                )?;
                rt.block_on(loader(&root, &metadata, &state, &state, BEFORE)?.load())?;
            }
        }
        assert!(
            failures.is_empty(),
            "expected timestamp parse refusal at (case, incoming) {failures:?}"
        );

        // Field order and whitespace are irrelevant. The reader publishes exactly
        // these original bytes and authenticates them again on restart.
        let reordered: String = format!(r#"{{ "signatures":{votes}, "signed":{body} }}"#);
        fs::write(&source, reordered.as_bytes())?;
        for _ in 0..2 {
            rt.block_on(loader(&root, &metadata, &state, &state, BEFORE)?.load())?;
            assert_eq!(fs::read(&saved)?, reordered.as_bytes());
        }
        drop(rt);
        work.close()?;
        Ok(())
    }

    /// A retained snapshot is an independent progress record. Its ambiguous
    /// map or invalid field must survive refusal even when the replacement is healthy.
    #[test]
    fn stored_snapshot_rejects_duplicate_names_and_null_optionals() -> Check {
        let rt: Runtime = runtime()?;
        let state: TempDir = TempDir::new()?;
        let source: PathBuf = Path::new(DATA).join("tuf-reference-impl/metadata");
        let root: Vec<u8> = fs::read(source.join("1.root.json"))?;
        let file: PathBuf = state.path().join("snapshot.json");
        let healthy: String = fs::read_to_string(source.join("snapshot.json"))?;
        let length: u64 = u64::try_from(healthy.len())?;
        let cap: tough::Limits = tough::Limits {
            max_snapshot_size: length,
            ..tough::Limits::default()
        };
        rt.block_on(
            loader(&root, &source, state.path(), state.path(), BEFORE)?
                .limits(cap)
                .load(),
        )?;
        assert_eq!(fs::read(&file)?, healthy.as_bytes());
        for (tag, field) in [
            (
                "escaped duplicate",
                r#""\u0074argets.json":{"version":8},"targets.json":{"#,
            ),
            ("explicit null length", r#""targets.json":{"length":null,"#),
            ("explicit null hashes", r#""targets.json":{"hashes":null,"#),
        ] {
            let changed_record: String = healthy.replacen(r#""targets.json": {"#, field, 1);
            assert_ne!(changed_record, healthy);
            fs::write(&file, changed_record.as_bytes())?;
            let result: Result<Repository, Error> =
                rt.block_on(loader(&root, &source, state.path(), state.path(), BEFORE)?.load());
            if matches!(
                result,
                Err(Error::ParseMetadata {
                    role: RoleType::Snapshot,
                    ..
                })
            ) {
                assert_eq!(fs::read(&file)?, changed_record.as_bytes());
            } else if let Err(rejection) = result {
                return Err(rejection.into());
            } else {
                return Err(format!("ambiguous snapshot record was replaced ({tag})").into());
            }
            fs::write(&file, healthy.as_bytes())?;
            rt.block_on(
                loader(&root, &source, state.path(), state.path(), BEFORE)?
                    .limits(cap)
                    .load(),
            )?;
        }
        drop(rt);
        state.close()?;
        Ok(())
    }
}
