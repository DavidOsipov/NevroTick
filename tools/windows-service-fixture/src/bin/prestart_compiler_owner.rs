// SPDX-License-Identifier: GPL-2.0-only
//! One fixed, diagnostic Framework64 C# compiler owner for the B1 pre-start helper.
//!
//! This executable accepts one canonical run UUID. The caller owns the two
//! dedicated Sandbox shares and the protected `ProgramData` parent. A successful
//! run records `OutputObservedOnly`; source-to-DLL admission additionally needs
//! an independently selected output pin and a held guest-to-WSL transfer.

#[cfg(any(windows, test))]
use std::time::{Duration, Instant};
use std::{env, process::ExitCode};

/// Canonical lowercase UUID text used only to select one private guest run root.
#[derive(Clone, Debug, Eq, PartialEq)]
struct RunId(String);

impl RunId {
    /// Reject arbitrary paths, options, mixed case, and the nil identifier.
    fn parse(value: &str) -> Option<Self> {
        let bytes = value.as_bytes();
        if bytes.len() != 36
            || bytes.iter().all(|byte| *byte == b'0' || *byte == b'-')
            || !bytes.iter().enumerate().all(|(index, byte)| {
                if matches!(index, 8 | 13 | 18 | 23) {
                    *byte == b'-'
                } else {
                    byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)
                }
            })
        {
            return None;
        }
        Some(Self(value.to_owned()))
    }

    /// Return the already checked path-safe component.
    #[cfg(windows)]
    fn text(&self) -> &str {
        &self.0
    }
}

/// Accept exactly one UTF-8 canonical run identifier, without option parsing.
fn only_run_id() -> Option<RunId> {
    let mut arguments = env::args_os();
    let _program = arguments.next()?;
    let candidate = arguments.next()?.into_string().ok()?;
    if arguments.next().is_some() {
        return None;
    }
    RunId::parse(&candidate)
}

/// Refuse non-Windows invocation and every malformed command before effects.
fn main() -> ExitCode {
    let Some(run_id) = only_run_id() else {
        eprintln!("prestart-compiler-owner:invalid-run-id");
        return ExitCode::FAILURE;
    };
    #[cfg(windows)]
    {
        native::run(&run_id)
    }
    #[cfg(not(windows))]
    {
        drop(run_id);
        eprintln!("prestart-compiler-owner:windows-only");
        ExitCode::FAILURE
    }
}

/// Decide whether an original process/job/pipe observation can settle this attempt.
#[cfg(any(windows, test))]
#[derive(Debug, Eq, PartialEq)]
enum Settlement<T> {
    /// The complete terminal observation was available within the original budget.
    Complete(T),
    /// The original absolute deadline still allows another observation.
    Pending(Duration),
    /// The deadline was reached before a complete observation could be accepted.
    Expired,
}

/// Apply the exclusive cutoff after collecting every original terminal observation.
#[cfg(any(windows, test))]
fn settle_before<T>(terminal: Option<T>, observed_at: Instant, deadline: Instant) -> Settlement<T> {
    if observed_at >= deadline {
        return Settlement::Expired;
    }
    match terminal {
        Some(terminal) => Settlement::Complete(terminal),
        None => Settlement::Pending(deadline.duration_since(observed_at)),
    }
}

/// Native actor, input, compiler-job, transfer and receipt custody for one run.
#[cfg(windows)]
mod native {
    use super::{RunId, Settlement, settle_before};
    use std::{
        ffi::c_void,
        fs::{self, File, OpenOptions},
        io::{Read, Seek, SeekFrom, Write},
        os::windows::{
            ffi::OsStrExt,
            fs::{MetadataExt, OpenOptionsExt},
            io::AsRawHandle,
        },
        path::{Path, PathBuf},
        ptr, thread,
        time::{Duration, Instant},
    };
    use windows_sys::Win32::{
        Foundation::{
            CloseHandle, ERROR_BROKEN_PIPE, ERROR_INSUFFICIENT_BUFFER, ERROR_NO_TOKEN, GENERIC_ALL,
            GENERIC_WRITE, GetLastError, HANDLE, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
            SetHandleInformation, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
        },
        Security::Cryptography::{BCRYPT_SHA256_ALGORITHM, CryptHashCertificate2},
        Security::{
            ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_REVISION, ACL_SIZE_INFORMATION,
            AclSizeInformation, AddAccessAllowedAceEx, CONTAINER_INHERIT_ACE, CheckTokenMembership,
            CreateWellKnownSid, DACL_SECURITY_INFORMATION, DuplicateToken, EqualSid, GetAce,
            GetAclInformation, GetFileSecurityW, GetSecurityDescriptorControl,
            GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, GetSidSubAuthority,
            GetSidSubAuthorityCount, GetTokenInformation, InitializeAcl,
            InitializeSecurityDescriptor, IsValidSid, OBJECT_INHERIT_ACE,
            OWNER_SECURITY_INFORMATION, PSID, SE_DACL_PROTECTED, SECURITY_ATTRIBUTES,
            SECURITY_DESCRIPTOR, SecurityImpersonation, SetSecurityDescriptorControl,
            SetSecurityDescriptorDacl, TOKEN_DUPLICATE, TOKEN_QUERY, TOKEN_USER, TokenElevation,
            TokenElevationType, TokenElevationTypeDefault, TokenIntegrityLevel, TokenUser,
            WinBuiltinAdministratorsSid, WinLocalSystemSid,
        },
        Storage::FileSystem::{
            CreateDirectoryW, DELETE, FILE_ALL_ACCESS, FILE_APPEND_DATA,
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_DELETE_CHILD, FILE_FLAG_OPEN_REPARSE_POINT,
            FILE_ID_INFO, FILE_SHARE_READ, FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA, FILE_WRITE_EA,
            FileIdInfo, GetFileInformationByHandleEx, WRITE_DAC, WRITE_OWNER,
        },
        System::{
            JobObjects::{
                CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
                JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
                QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
            },
            Pipes::{CreatePipe, PeekNamedPipe},
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
                DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess,
                GetCurrentThread, GetExitCodeProcess, InitializeProcThreadAttributeList,
                OpenProcessToken, OpenThreadToken, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                PROC_THREAD_ATTRIBUTE_JOB_LIST, PROCESS_INFORMATION, QueryFullProcessImageNameW,
                ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW, TerminateProcess,
                UpdateProcThreadAttribute, WaitForSingleObject,
            },
        },
    };

    /// Fixed, distinct guest transfer endpoints; each share belongs to one run.
    const INPUT: &str = r"C:\SandboxInput";
    /// The output share starts empty and receives a bounded copy and receipt.
    const OUTPUT: &str = r"C:\SandboxOutput";
    /// Protected guest-local parent, prepared before this actor is invoked.
    const PRIVATE_PARENT: &str = r"C:\ProgramData\NevroTick\B1Prestart";
    /// The selected x64 Framework compiler and reference directory.
    const FRAMEWORK: &str = r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319";
    /// Exact source order and independently pinned source bytes.
    const SOURCES: [(&str, &str); 4] = [
        (
            "prestart_actor_token.cs",
            "b36ac697c3959c957361feff7779860abd3c7d7b67c85f30fc496145e33da4b1",
        ),
        (
            "prestart_observer_child.cs",
            "f53b93efd6bedab83d755552d4b58ca041de57ba77ec52663d81d786ad3f9581",
        ),
        (
            "prestart_archive_facts.cs",
            "59d22b378eca578e10f5c62a407c44571212d1b95fe41c23ab0bdfa52d4e5411",
        ),
        (
            "prestart_scm_window.cs",
            "7e1ea7a721f45796ef6f176115029f16c7bdf9f99fb1e097aef9f4e96427629b",
        ),
    ];
    /// Reference order matches the separately checked WSL compiler plan.
    const REFERENCES: [&str; 4] = [
        "mscorlib.dll",
        "System.dll",
        "System.Core.dll",
        "System.Security.dll",
    ];
    /// Only this DLL leaf is admitted from the private compiler output.
    const DLL: &str = "prestart_deployment_helpers.dll";
    /// All fixed arguments, including order, match `prestart_helper_build.compiler_args`.
    const ARGS: [&str; 16] = [
        "/nologo",
        "/noconfig",
        "/target:library",
        "/platform:x64",
        "/warnaserror+",
        "/debug-",
        "/nostdlib+",
        "/out:output/prestart_deployment_helpers.dll",
        "/reference:C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319\\mscorlib.dll",
        "/reference:C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319\\System.dll",
        "/reference:C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319\\System.Core.dll",
        "/reference:C:\\Windows\\Microsoft.NET\\Framework64\\v4.0.30319\\System.Security.dll",
        "source/prestart_actor_token.cs",
        "source/prestart_observer_child.cs",
        "source/prestart_archive_facts.cs",
        "source/prestart_scm_window.cs",
    ];
    /// Bounded work before forced recovery.
    const WORK: Duration = Duration::from_secs(120);
    /// Separate finite retirement allowance after a failed or timed-out run.
    const RETIRE: Duration = Duration::from_secs(30);
    /// Maximum compiler/reference input is larger than the four source bounds.
    const MAX_SYSTEM_FILE: u64 = 32 * 1024 * 1024;
    /// Per-source bound shared with the WSL plan.
    const MAX_SOURCE: u64 = 128 * 1024;
    /// Maximum observed or transferred candidate DLL.
    const MAX_DLL: u64 = 2 * 1024 * 1024;
    /// A diagnostic stream exceeding this limit is a refused compile.
    const MAX_STREAM: usize = 64 * 1024;
    /// The private job permits a finite compiler process tree.
    const PROCESS_LIMIT: u32 = 8;
    /// The diagnostic job is bounded independently of the host watchdog.
    const JOB_MEMORY: usize = 1024 * 1024 * 1024;

    /// A fixed-stage refusal with original Win32 code when applicable.
    #[derive(Clone, Copy, Debug)]
    struct Fault {
        /// Stable refusal stage for the terminal receipt.
        stage: &'static str,
        /// Immediately captured Win32 or standard-library OS error code.
        code: u32,
        /// Whether native and private scratch custody was confirmed terminal.
        settled: bool,
    }

    impl Fault {
        /// Record a source or policy refusal without claiming an OS error.
        const fn at(stage: &'static str) -> Self {
            Self {
                stage,
                code: 0,
                settled: true,
            }
        }

        /// Record a native failure before another call changes last-error.
        fn native(stage: &'static str) -> Self {
            #[expect(unsafe_code, reason = "capture the immediately failing Win32 call")]
            // SAFETY: GetLastError takes no pointers and is called on the same thread.
            let code = unsafe { GetLastError() };
            Self {
                stage,
                code,
                settled: true,
            }
        }

        /// Preserve a standard-library OS failure as a numeric code only.
        fn io(stage: &'static str, error: &std::io::Error) -> Self {
            Self {
                stage,
                code: error
                    .raw_os_error()
                    .and_then(|v| u32::try_from(v).ok())
                    .unwrap_or(0),
                settled: true,
            }
        }
    }

    /// One real Win32 handle; explicit closes participate in a clean receipt.
    struct Handle(Option<HANDLE>);

    impl Handle {
        /// Take exactly one non-null, non-sentinel owned result.
        /// # Errors
        ///
        /// Rejects a null or sentinel native handle.
        fn new(raw: HANDLE, stage: &'static str) -> Result<Self, Fault> {
            if raw.is_null() || raw == INVALID_HANDLE_VALUE {
                Err(Fault::at(stage))
            } else {
                Ok(Self(Some(raw)))
            }
        }

        /// Borrow only while the owner is live.
        fn raw(&self) -> HANDLE {
            self.0.unwrap_or(ptr::null_mut())
        }

        /// Close once; a failed close prevents clean completion.
        /// # Errors
        ///
        /// Reports a failed native handle close.
        fn close(&mut self) -> Result<(), Fault> {
            if let Some(raw) = self.0.take() {
                #[expect(unsafe_code, reason = "explicitly release one owned Windows handle")]
                // SAFETY: This handle came from a successful native create/open.
                let ok = unsafe { CloseHandle(raw) };
                if ok == 0 {
                    return Err(Fault::native("close-handle"));
                }
            }
            Ok(())
        }
    }

    impl Drop for Handle {
        /// Last-resort cleanup is not counted as an observed successful close.
        fn drop(&mut self) {
            if let Some(raw) = self.0.take() {
                #[expect(unsafe_code, reason = "best-effort release on an incomplete path")]
                // SAFETY: Only this owner retained the real handle.
                let _closed = unsafe { CloseHandle(raw) };
            }
        }
    }

    /// A held direct file with original content and stable native file identity.
    struct HeldFile {
        /// Original direct path used for identity rechecks.
        path: PathBuf,
        /// Open read handle denying outside write and delete sharing.
        file: File,
        /// Bounded original bytes retained through the compiler effect.
        bytes: Vec<u8>,
        /// Observed SHA-256 of those exact held bytes.
        digest: String,
        /// Held volume serial and 128-bit file identifier.
        identity: (u64, [u8; 16]),
    }

    impl HeldFile {
        /// Open without write/delete sharing and hash bounded original bytes.
        /// # Errors
        ///
        /// Rejects a changed, indirect, oversized, unreadable or unhashable file.
        fn open(path: PathBuf, max: u64, stage: &'static str) -> Result<Self, Fault> {
            let metadata = fs::symlink_metadata(&path).map_err(|e| Fault::io(stage, &e))?;
            if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            {
                return Err(Fault::at(stage));
            }
            let mut file = OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&path)
                .map_err(|e| Fault::io(stage, &e))?;
            let identity = file_identity(&file)?;
            let bytes = read_bounded(&mut file, max, stage)?;
            if bytes.is_empty() {
                return Err(Fault::at(stage));
            }
            let digest = hash_hex(&bytes)?;
            Ok(Self {
                path,
                file,
                bytes,
                digest,
                identity,
            })
        }

        /// Reopen the named path and recheck held identity and exact bytes.
        /// # Errors
        ///
        /// Rejects a path whose current file identity or bytes differ from the held file.
        fn confirm(&mut self, stage: &'static str) -> Result<(), Fault> {
            let current = HeldFile::open(
                self.path.clone(),
                u64::try_from(self.bytes.len()).map_err(|_| Fault::at(stage))?,
                stage,
            )?;
            if current.identity != self.identity
                || current.digest != self.digest
                || current.bytes != self.bytes
            {
                return Err(Fault::at(stage));
            }
            self.file
                .seek(SeekFrom::Start(0))
                .map_err(|e| Fault::io(stage, &e))?;
            let held = read_bounded(
                &mut self.file,
                u64::try_from(self.bytes.len()).map_err(|_| Fault::at(stage))?,
                stage,
            )?;
            if held != self.bytes || file_identity(&self.file)? != self.identity {
                return Err(Fault::at(stage));
            }
            Ok(())
        }
    }

    /// Hash arbitrary bounded bytes using the OS CNG-backed function.
    /// # Errors
    ///
    /// Rejects an oversized input or an unavailable or malformed OS hash result.
    fn hash_hex(bytes: &[u8]) -> Result<String, Fault> {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut digest = [0u8; 32];
        let mut length = 32u32;
        let input_len = u32::try_from(bytes.len()).map_err(|_| Fault::at("hash-size"))?;
        #[expect(
            unsafe_code,
            reason = "hash one initialized bounded byte slice into a 32-byte output"
        )]
        // SAFETY: Both slices remain live for the synchronous call; lengths match.
        let ok = unsafe {
            CryptHashCertificate2(
                BCRYPT_SHA256_ALGORITHM,
                0,
                ptr::null(),
                bytes.as_ptr(),
                input_len,
                digest.as_mut_ptr(),
                &raw mut length,
            )
        };
        if ok == 0 {
            return Err(Fault::native("hash"));
        }
        if length != 32 {
            return Err(Fault::at("hash-length"));
        }
        let mut text = String::with_capacity(64);
        for byte in digest {
            text.push(char::from(HEX[usize::from(byte >> 4)]));
            text.push(char::from(HEX[usize::from(byte & 15)]));
        }
        Ok(text)
    }

    /// Read at most `max` bytes plus one excess probe from an already held file.
    /// # Errors
    ///
    /// Reports read errors or an input beyond the specified byte limit.
    fn read_bounded(file: &mut File, max: u64, stage: &'static str) -> Result<Vec<u8>, Fault> {
        let mut body = Vec::new();
        file.take(max + 1)
            .read_to_end(&mut body)
            .map_err(|e| Fault::io(stage, &e))?;
        if u64::try_from(body.len()).map_err(|_| Fault::at(stage))? > max {
            return Err(Fault::at(stage));
        }
        Ok(body)
    }

    /// Identify the held file by volume and 128-bit file ID, not its path text.
    /// # Errors
    ///
    /// Reports a failed native file-identity query.
    fn file_identity(file: &File) -> Result<(u64, [u8; 16]), Fault> {
        let mut info = FILE_ID_INFO::default();
        #[expect(
            unsafe_code,
            reason = "query the live file handle into an initialized ABI struct"
        )]
        // SAFETY: The borrowed File owns a valid handle and `info` is writable.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileIdInfo,
                (&raw mut info).cast::<c_void>(),
                u32::try_from(size_of::<FILE_ID_INFO>()).map_err(|_| Fault::at("file-id-size"))?,
            )
        };
        if ok == 0 {
            return Err(Fault::native("file-id"));
        }
        Ok((info.VolumeSerialNumber, info.FileId.Identifier))
    }

    /// Return NUL-terminated Windows UTF-16 without accepting internal NULs.
    /// # Errors
    ///
    /// Rejects an embedded NUL or a UTF-16 value beyond the fixed bound.
    fn wide(value: &str) -> Result<Vec<u16>, Fault> {
        if value.contains('\0') {
            return Err(Fault::at("wide-nul"));
        }
        Ok(std::ffi::OsStr::new(value)
            .encode_wide()
            .chain([0])
            .collect())
    }

    /// Reject reparse points and mismatched directory types at an owned path.
    /// # Errors
    ///
    /// Rejects an unavailable, indirect or non-directory path.
    fn direct_directory(path: &Path, stage: &'static str) -> Result<(), Fault> {
        let info = fs::symlink_metadata(path).map_err(|e| Fault::io(stage, &e))?;
        if !info.is_dir() || info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(Fault::at(stage));
        }
        Ok(())
    }

    /// Require one exact leaf inventory, including no hidden extra file.
    /// # Errors
    ///
    /// Rejects an unreadable directory or any missing or extra leaf.
    fn exact_names(path: &Path, expected: &[&str], stage: &'static str) -> Result<(), Fault> {
        let mut names = Vec::new();
        for item in fs::read_dir(path).map_err(|e| Fault::io(stage, &e))? {
            let item = item.map_err(|e| Fault::io(stage, &e))?;
            names.push(item.file_name().to_string_lossy().into_owned());
            if names.len() > expected.len() {
                return Err(Fault::at(stage));
            }
        }
        names.sort_unstable();
        let mut wanted: Vec<&str> = expected.to_vec();
        wanted.sort_unstable();
        if names != wanted {
            return Err(Fault::at(stage));
        }
        Ok(())
    }

    /// Capture one bounded OS security descriptor while its path is fixed.
    ///
    /// # Errors
    ///
    /// Reports a failed, oversized or unavailable native descriptor query.
    fn read_file_security(path: &Path) -> Result<Vec<u64>, Fault> {
        let path_text = path.to_str().ok_or(Fault::at("acl-path-encoding"))?;
        let name = wide(path_text)?;
        let mut needed = 0u32;
        let requested = DACL_SECURITY_INFORMATION | OWNER_SECURITY_INFORMATION;
        #[expect(unsafe_code, reason = "size one guest file security descriptor")]
        // SAFETY: The fixed path is NUL-terminated; the null output is a size probe.
        let first = unsafe {
            GetFileSecurityW(
                name.as_ptr(),
                requested,
                ptr::null_mut(),
                0,
                &raw mut needed,
            )
        };
        if first != 0
            || Fault::native("acl-size").code != ERROR_INSUFFICIENT_BUFFER
            || needed == 0
            || needed > 8192
        {
            return Err(Fault::at("acl-size"));
        }
        let mut words = vec![
            0u64;
            usize::try_from(needed)
                .map_err(|_| Fault::at("acl-size"))?
                .div_ceil(8)
        ];
        #[expect(
            unsafe_code,
            reason = "capture one bounded guest file security descriptor"
        )]
        // SAFETY: The aligned allocation has at least `needed` writable bytes.
        let ok = unsafe {
            GetFileSecurityW(
                name.as_ptr(),
                requested,
                words.as_mut_ptr().cast(),
                needed,
                &raw mut needed,
            )
        };
        if ok == 0 {
            return Err(Fault::native("acl-read"));
        }
        Ok(words)
    }

    /// Whether the captured DACL must refuse inherited parent ACE changes.
    #[derive(Clone, Copy)]
    enum AclControlRequirement {
        /// A pre-existing container root must have the protected DACL control bit.
        Protected,
        /// A child may inherit from its already admitted protected parent.
        InheritanceAllowed,
    }

    /// Refuse a null/writable-by-others DACL on a guest staging ancestor or leaf.
    ///
    /// The trusted local Administrators and SYSTEM principals may retain host
    /// recovery authority. This check cannot establish who can write the host
    /// side of a mapped Sandbox share; that remains a dispatch precondition.
    /// # Errors
    ///
    /// Rejects an unavailable or unprotected descriptor, foreign owner, malformed ACE or outside writer.
    fn require_protected_acl(
        path: &Path,
        actor_sid: PSID,
        control_requirement: AclControlRequirement,
    ) -> Result<(), Fault> {
        let mut words = read_file_security(path)?;
        let descriptor = words.as_mut_ptr().cast();
        let mut present = 0;
        let mut dacl = ptr::null_mut();
        let mut defaulted = 0;
        #[expect(unsafe_code, reason = "inspect actual DACL presence and pointer")]
        // SAFETY: The OS filled the live descriptor buffer.
        let ok = unsafe {
            GetSecurityDescriptorDacl(
                descriptor,
                &raw mut present,
                &raw mut dacl,
                &raw mut defaulted,
            )
        };
        if ok == 0 {
            return Err(Fault::native("acl-dacl"));
        }
        if present == 0 || dacl.is_null() || defaulted != 0 {
            return Err(Fault::at("acl-unprotected"));
        }
        if let AclControlRequirement::Protected = control_requirement {
            let mut control = 0u16;
            let mut revision = 0u32;
            #[expect(unsafe_code, reason = "read the captured descriptor control bits")]
            // SAFETY: The descriptor remains in the live OS-filled buffer; both
            // output scalars are writable through this synchronous call.
            let ok = unsafe {
                GetSecurityDescriptorControl(descriptor, &raw mut control, &raw mut revision)
            };
            if ok == 0 {
                return Err(Fault::native("acl-control"));
            }
            if control & SE_DACL_PROTECTED == 0 {
                return Err(Fault::at("acl-inherits-parent"));
            }
        }
        let mut owner = ptr::null_mut();
        #[expect(unsafe_code, reason = "read guest file owner from the live descriptor")]
        // SAFETY: Descriptor and owner output remain live.
        let ok =
            unsafe { GetSecurityDescriptorOwner(descriptor, &raw mut owner, &raw mut defaulted) };
        if ok == 0 {
            return Err(Fault::native("acl-owner"));
        }
        if owner.is_null() {
            return Err(Fault::at("acl-owner"));
        }
        let mut admins = [0u64; 16];
        let mut admin_size =
            u32::try_from(size_of_val(&admins)).map_err(|_| Fault::at("acl-sid-size"))?;
        #[expect(unsafe_code, reason = "construct the trusted local Administrators SID")]
        // SAFETY: The aligned SID buffer and size pointer are writable.
        let ok = unsafe {
            CreateWellKnownSid(
                WinBuiltinAdministratorsSid,
                ptr::null_mut(),
                admins.as_mut_ptr().cast(),
                &raw mut admin_size,
            )
        };
        if ok == 0 {
            return Err(Fault::native("acl-admin-sid"));
        }
        let mut system = [0u64; 16];
        let mut system_size =
            u32::try_from(size_of_val(&system)).map_err(|_| Fault::at("acl-sid-size"))?;
        #[expect(unsafe_code, reason = "construct the trusted LocalSystem SID")]
        // SAFETY: The aligned SID buffer and size pointer are writable.
        let ok = unsafe {
            CreateWellKnownSid(
                WinLocalSystemSid,
                ptr::null_mut(),
                system.as_mut_ptr().cast(),
                &raw mut system_size,
            )
        };
        if ok == 0 {
            return Err(Fault::native("acl-system-sid"));
        }
        let mut allowed = |sid: PSID| {
            #[expect(unsafe_code, reason = "compare live OS-produced SIDs")]
            // SAFETY: All compared SID buffers remain live throughout the closure.
            let actor = unsafe { EqualSid(sid, actor_sid) } != 0;
            #[expect(unsafe_code, reason = "compare live OS-produced SIDs")]
            // SAFETY: All compared SID buffers remain live throughout the closure.
            let admin = unsafe { EqualSid(sid, admins.as_mut_ptr().cast()) } != 0;
            #[expect(unsafe_code, reason = "compare live OS-produced SIDs")]
            // SAFETY: All compared SID buffers remain live throughout the closure.
            let local_system = unsafe { EqualSid(sid, system.as_mut_ptr().cast()) } != 0;
            actor || admin || local_system
        };
        if !allowed(owner) {
            return Err(Fault::at("acl-owner-foreign"));
        }
        require_allowed_aces(dacl, &mut allowed)
    }

    /// Inspect each bounded standard ACE for outside writer authority.
    ///
    /// # Errors
    ///
    /// Rejects malformed or unsupported ACEs and outside writers.
    fn require_allowed_aces(
        dacl: *mut ACL,
        allowed: &mut impl FnMut(PSID) -> bool,
    ) -> Result<(), Fault> {
        const WRITE: u32 = GENERIC_WRITE
            | GENERIC_ALL
            | FILE_WRITE_DATA
            | FILE_APPEND_DATA
            | FILE_WRITE_EA
            | FILE_WRITE_ATTRIBUTES
            | FILE_DELETE_CHILD
            | DELETE
            | WRITE_DAC
            | WRITE_OWNER;
        let mut sizing = ACL_SIZE_INFORMATION::default();
        #[expect(unsafe_code, reason = "bound the observed guest DACL ACE inventory")]
        // SAFETY: The OS returned a live DACL and writable sizing output.
        let ok = unsafe {
            GetAclInformation(
                dacl,
                (&raw mut sizing).cast(),
                u32::try_from(size_of_val(&sizing)).map_err(|_| Fault::at("acl-ace-size"))?,
                AclSizeInformation,
            )
        };
        if ok == 0 {
            return Err(Fault::native("acl-aces"));
        }
        if sizing.AceCount > 64 || sizing.AclBytesInUse > 8192 {
            return Err(Fault::at("acl-aces-bound"));
        }
        for index in 0..sizing.AceCount {
            let mut raw = ptr::null_mut();
            #[expect(unsafe_code, reason = "read one indexed ACE from the captured DACL")]
            // SAFETY: Index is below the checked ACE count; output is writable.
            let ok = unsafe { GetAce(dacl, index, &raw mut raw) };
            if ok == 0 {
                return Err(Fault::native("acl-ace"));
            }
            if raw.is_null() {
                return Err(Fault::at("acl-ace-null"));
            }
            #[expect(unsafe_code, reason = "read only the fixed-size ACE header first")]
            // SAFETY: GetAce returned a live ACE with at least its header.
            let header = unsafe { ptr::read_unaligned(raw.cast::<ACE_HEADER>()) };
            if usize::from(header.AceSize) < size_of::<ACCESS_ALLOWED_ACE>() + 4 {
                return Err(Fault::at("acl-short-ace"));
            }
            #[expect(
                unsafe_code,
                reason = "locate the SID count within a bounded standard ACE"
            )]
            // SAFETY: The checked ACE size includes the eight-byte SID header.
            let count_ptr = unsafe { raw.cast::<u8>().add(9) };
            #[expect(unsafe_code, reason = "read one bounded SID subauthority count byte")]
            // SAFETY: The pointer is within the checked ACE extent.
            let count = unsafe { *count_ptr };
            if count > 15 || 8 + 4 * usize::from(count) > usize::from(header.AceSize) - 8 {
                return Err(Fault::at("acl-sid-extent"));
            }
            let ace = raw.cast::<ACCESS_ALLOWED_ACE>();
            #[expect(unsafe_code, reason = "read a bounded standard ACE header and mask")]
            // SAFETY: GetAce supplied a live ACE pointer inside the DACL.
            let value = unsafe { ptr::read_unaligned(ace) };
            match value.Header.AceType {
                1 => {} // Standard deny ACE cannot add writer authority.
                0 => {
                    if value.Mask & WRITE != 0 {
                        #[expect(
                            unsafe_code,
                            reason = "locate the SID inside a standard allow ACE"
                        )]
                        // SAFETY: A standard ACCESS_ALLOWED_ACE contains SidStart.
                        let sid = unsafe { ptr::addr_of!((*ace).SidStart).cast_mut().cast() };
                        #[expect(unsafe_code, reason = "validate the bounded standard ACE SID")]
                        // SAFETY: The SID's declared count fits within the ACE extent.
                        let valid = unsafe { IsValidSid(sid) };
                        if valid == 0 {
                            return Err(Fault::at("acl-invalid-sid"));
                        }
                        if !allowed(sid) {
                            return Err(Fault::at("acl-outside-writer"));
                        }
                    }
                }
                _ => return Err(Fault::at("acl-unknown-ace")),
            }
        }
        Ok(())
    }

    /// Capture exact current-process token and ensure no thread impersonation.
    struct Actor {
        /// Held primary process token used for current-authority rechecks.
        token: Handle,
        /// Aligned token-user buffer retained for the actor SID lifetime.
        sid: Vec<u64>,
    }

    impl Actor {
        /// Require a genuine ordinary medium-integrity primary actor.
        /// # Errors
        ///
        /// Rejects impersonation, an unavailable token or a nonordinary actor.
        fn current() -> Result<Self, Fault> {
            let mut thread_token = ptr::null_mut();
            #[expect(unsafe_code, reason = "obtain the current thread pseudo-handle")]
            // SAFETY: GetCurrentThread returns a pseudo-handle for this live thread.
            let current_thread = unsafe { GetCurrentThread() };
            #[expect(
                unsafe_code,
                reason = "query current thread impersonation without changing it"
            )]
            // SAFETY: The pseudo-handle is valid; the token output is writable.
            let opened =
                unsafe { OpenThreadToken(current_thread, TOKEN_QUERY, 1, &raw mut thread_token) };
            if opened != 0 {
                let mut owned = Handle::new(thread_token, "thread-token")?;
                owned.close()?;
                return Err(Fault::at("impersonating-actor"));
            }
            let error = Fault::native("thread-token");
            if error.code != ERROR_NO_TOKEN {
                return Err(error);
            }
            let mut raw = ptr::null_mut();
            #[expect(unsafe_code, reason = "obtain the current process pseudo-handle")]
            // SAFETY: GetCurrentProcess returns a pseudo-handle for this process.
            let current_process = unsafe { GetCurrentProcess() };
            #[expect(
                unsafe_code,
                reason = "open the current process primary token for observation"
            )]
            // SAFETY: The pseudo-handle is valid; the token output is writable.
            let ok = unsafe {
                OpenProcessToken(current_process, TOKEN_QUERY | TOKEN_DUPLICATE, &raw mut raw)
            };
            if ok == 0 {
                return Err(Fault::native("process-token"));
            }
            let token = Handle::new(raw, "process-token")?;
            let sid = token_data(token.raw(), TokenUser, "actor-user")?;
            require_ordinary(token.raw())?;
            Ok(Self { token, sid })
        }

        /// Compare child user and ordinary authority while still suspended.
        /// # Errors
        ///
        /// Rejects an unqueryable, privileged or different child token.
        fn verify_child(&self, process: HANDLE) -> Result<(), Fault> {
            let mut raw = ptr::null_mut();
            #[expect(
                unsafe_code,
                reason = "observe the original suspended child primary token"
            )]
            // SAFETY: The original process handle remains owned; output is writable.
            let ok =
                unsafe { OpenProcessToken(process, TOKEN_QUERY | TOKEN_DUPLICATE, &raw mut raw) };
            if ok == 0 {
                return Err(Fault::native("child-token"));
            }
            let mut child = Handle::new(raw, "child-token")?;
            require_ordinary(child.raw())?;
            let child_user = token_data(child.raw(), TokenUser, "child-user")?;
            let same = same_token_user(&self.sid, &child_user)?;
            child.close()?;
            if !same {
                return Err(Fault::at("child-actor-mismatch"));
            }
            Ok(())
        }

        /// Borrow the original SID for the exact private DACL.
        /// # Errors
        ///
        /// Rejects an invalid held actor SID.
        fn user_sid(&self) -> Result<PSID, Fault> {
            token_user_sid(&self.sid)
        }
    }

    /// Query one bounded token-information buffer with eight-byte alignment.
    /// # Errors
    ///
    /// Rejects a failed or oversized token-information query.
    fn token_data(token: HANDLE, class: i32, stage: &'static str) -> Result<Vec<u64>, Fault> {
        let mut needed = 0u32;
        #[expect(unsafe_code, reason = "size a token information buffer")]
        // SAFETY: The token is live; null output with zero length is a sizing probe.
        let first =
            unsafe { GetTokenInformation(token, class, ptr::null_mut(), 0, &raw mut needed) };
        if first != 0
            || Fault::native(stage).code != ERROR_INSUFFICIENT_BUFFER
            || needed == 0
            || needed > 4096
        {
            return Err(Fault::at(stage));
        }
        let words = usize::try_from(needed)
            .map_err(|_| Fault::at(stage))?
            .div_ceil(8);
        let mut buffer = vec![0u64; words];
        let mut actual = needed;
        #[expect(unsafe_code, reason = "capture one bounded token information result")]
        // SAFETY: The aligned buffer has at least `needed` writable bytes.
        let ok = unsafe {
            GetTokenInformation(
                token,
                class,
                buffer.as_mut_ptr().cast(),
                needed,
                &raw mut actual,
            )
        };
        if ok == 0 {
            return Err(Fault::native(stage));
        }
        if actual == 0 || actual > needed {
            return Err(Fault::at(stage));
        }
        Ok(buffer)
    }

    /// Read a token user's OS-produced SID pointer while its buffer remains live.
    /// # Errors
    ///
    /// Rejects a short or invalid token-user buffer.
    fn token_user_sid(buffer: &[u64]) -> Result<PSID, Fault> {
        if buffer.len() * 8 < size_of::<TOKEN_USER>() {
            return Err(Fault::at("user-size"));
        }
        #[expect(unsafe_code, reason = "read one aligned OS token-user structure")]
        // SAFETY: The token query filled this aligned buffer and its header fits.
        let user = unsafe { ptr::read(buffer.as_ptr().cast::<TOKEN_USER>()) };
        if user.User.Sid.is_null() {
            return Err(Fault::at("user-sid"));
        }
        Ok(user.User.Sid)
    }

    /// Compare actual user SIDs while both token query buffers remain live.
    /// # Errors
    ///
    /// Rejects either invalid user SID.
    fn same_token_user(left: &[u64], right: &[u64]) -> Result<bool, Fault> {
        let first = token_user_sid(left)?;
        let second = token_user_sid(right)?;
        #[expect(unsafe_code, reason = "compare two OS-produced live user SIDs")]
        // SAFETY: Both SID pointers refer into still-live token buffers.
        let same = unsafe { EqualSid(first, second) };
        Ok(same != 0)
    }

    /// Enforce medium integrity, no elevation or split admin token, and no active admin SID.
    /// # Errors
    ///
    /// Rejects elevated, nonmedium or administrator authority and token query failures.
    fn require_ordinary(token: HANDLE) -> Result<(), Fault> {
        let elevation = token_data(token, TokenElevation, "token-elevation")?;
        let kind = token_data(token, TokenElevationType, "token-elevation-type")?;
        let label = token_data(token, TokenIntegrityLevel, "token-integrity")?;
        if elevation[0] != 0
            || kind[0]
                != u64::try_from(TokenElevationTypeDefault).map_err(|_| Fault::at("token-type"))?
        {
            return Err(Fault::at("elevated-actor"));
        }
        #[expect(unsafe_code, reason = "read the OS-produced mandatory label header")]
        // SAFETY: The aligned token buffer contains the fixed-size label header.
        let mandatory = unsafe {
            ptr::read(
                label
                    .as_ptr()
                    .cast::<windows_sys::Win32::Security::TOKEN_MANDATORY_LABEL>(),
            )
        };
        let sid = mandatory.Label.Sid;
        if sid.is_null() {
            return Err(Fault::at("integrity-sid"));
        }
        #[expect(
            unsafe_code,
            reason = "read the last subauthority of a live OS integrity SID"
        )]
        // SAFETY: The SID points into the live OS token buffer.
        let count_ptr = unsafe { GetSidSubAuthorityCount(sid) };
        if count_ptr.is_null() {
            return Err(Fault::at("integrity-count"));
        }
        #[expect(unsafe_code, reason = "read the validated SID subauthority count")]
        // SAFETY: `count_ptr` belongs to the live SID and is readable.
        let count = unsafe { *count_ptr };
        if count == 0 {
            return Err(Fault::at("integrity-count"));
        }
        #[expect(unsafe_code, reason = "locate the final mandatory integrity RID")]
        // SAFETY: The OS SID has `count` subauthorities.
        let rid = unsafe { GetSidSubAuthority(sid, u32::from(count - 1)) };
        if rid.is_null() {
            return Err(Fault::at("integrity-rid"));
        }
        #[expect(unsafe_code, reason = "read the final OS integrity RID")]
        // SAFETY: The selected pointer lies within the live SID.
        let level = unsafe { *rid };
        if level != 0x2000 {
            return Err(Fault::at("non-medium-actor"));
        }
        let mut admins = [0u64; 16];
        let mut bytes =
            u32::try_from(size_of_val(&admins)).map_err(|_| Fault::at("admin-sid-size"))?;
        #[expect(unsafe_code, reason = "create the fixed built-in Administrators SID")]
        // SAFETY: The aligned buffer and size pointer are writable.
        let created = unsafe {
            CreateWellKnownSid(
                WinBuiltinAdministratorsSid,
                ptr::null_mut(),
                admins.as_mut_ptr().cast(),
                &raw mut bytes,
            )
        };
        if created == 0 {
            return Err(Fault::native("admin-sid"));
        }
        let mut duplicate_raw = ptr::null_mut();
        #[expect(unsafe_code, reason = "derive a separate token for the membership API")]
        // SAFETY: The primary token has TOKEN_DUPLICATE and remains live.
        let duplicated =
            unsafe { DuplicateToken(token, SecurityImpersonation, &raw mut duplicate_raw) };
        if duplicated == 0 {
            return Err(Fault::native("admin-token-duplicate"));
        }
        let mut duplicate = Handle::new(duplicate_raw, "admin-impersonation-token")?;
        let mut member = 0;
        #[expect(
            unsafe_code,
            reason = "check active Administrator membership of the effective token"
        )]
        // SAFETY: The impersonation token and built-in SID stay live.
        let checked = unsafe {
            CheckTokenMembership(duplicate.raw(), admins.as_mut_ptr().cast(), &raw mut member)
        };
        let failed = if checked == 0 {
            Some(Fault::native("admin-membership"))
        } else {
            None
        };
        duplicate.close()?;
        if let Some(error) = failed {
            return Err(error);
        }
        if member != 0 {
            return Err(Fault::at("administrator-actor"));
        }
        Ok(())
    }

    /// Build a self-contained ACL granting only the actor and `LocalSystem`.
    ///
    /// # Errors
    ///
    /// Reports a failed native SID or ACL construction call.
    fn private_acl(actor_sid: PSID) -> Result<[u64; 128], Fault> {
        let mut system = [0u64; 16];
        let mut sid_bytes =
            u32::try_from(size_of_val(&system)).map_err(|_| Fault::at("system-sid-size"))?;
        #[expect(unsafe_code, reason = "create the fixed LocalSystem SID")]
        // SAFETY: The aligned buffer and size are writable.
        let made = unsafe {
            CreateWellKnownSid(
                WinLocalSystemSid,
                ptr::null_mut(),
                system.as_mut_ptr().cast(),
                &raw mut sid_bytes,
            )
        };
        if made == 0 {
            return Err(Fault::native("system-sid"));
        }
        let mut acl = [0u64; 128];
        #[expect(unsafe_code, reason = "initialize a bounded private ACL")]
        // SAFETY: The 1024-byte aligned allocation can hold two short SID ACEs.
        let initialized = unsafe { InitializeAcl(acl.as_mut_ptr().cast(), 1024, ACL_REVISION) };
        if initialized == 0 {
            return Err(Fault::native("private-acl"));
        }
        let inherit = OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE;
        #[expect(
            unsafe_code,
            reason = "grant the current actor sole ordinary directory authority"
        )]
        // SAFETY: Both initialized ACL and live token SID remain valid.
        let owner_ace = unsafe {
            AddAccessAllowedAceEx(
                acl.as_mut_ptr().cast(),
                ACL_REVISION,
                inherit,
                FILE_ALL_ACCESS,
                actor_sid,
            )
        };
        if owner_ace == 0 {
            return Err(Fault::native("private-owner-ace"));
        }
        #[expect(
            unsafe_code,
            reason = "retain LocalSystem recovery access to the private directory"
        )]
        // SAFETY: The initialized ACL and fixed System SID remain valid.
        let system_ace = unsafe {
            AddAccessAllowedAceEx(
                acl.as_mut_ptr().cast(),
                ACL_REVISION,
                inherit,
                FILE_ALL_ACCESS,
                system.as_mut_ptr().cast(),
            )
        };
        if system_ace == 0 {
            return Err(Fault::native("private-system-ace"));
        }
        Ok(acl)
    }

    /// Create a new directory with a protected, inheritable user+SYSTEM DACL.
    /// # Errors
    ///
    /// Reports DACL construction or atomic directory-creation failure.
    fn create_private_dir(path: &Path, actor_sid: PSID) -> Result<(), Fault> {
        let mut acl = private_acl(actor_sid)?;
        let mut descriptor = SECURITY_DESCRIPTOR::default();
        #[expect(
            unsafe_code,
            reason = "initialize the private self-relative input descriptor"
        )]
        // SAFETY: The descriptor is writable and lives through directory creation.
        let initialized = unsafe { InitializeSecurityDescriptor((&raw mut descriptor).cast(), 1) };
        if initialized == 0 {
            return Err(Fault::native("private-descriptor"));
        }
        #[expect(unsafe_code, reason = "attach the non-null exact DACL")]
        // SAFETY: The initialized ACL and descriptor remain live.
        let attached = unsafe {
            SetSecurityDescriptorDacl(
                (&raw mut descriptor).cast(),
                1,
                acl.as_mut_ptr().cast::<ACL>(),
                0,
            )
        };
        if attached == 0 {
            return Err(Fault::native("private-dacl"));
        }
        #[expect(
            unsafe_code,
            reason = "disable broad inherited ACEs on the new private root"
        )]
        // SAFETY: The initialized descriptor is writable and remains live.
        let protected = unsafe {
            SetSecurityDescriptorControl(
                (&raw mut descriptor).cast(),
                SE_DACL_PROTECTED,
                SE_DACL_PROTECTED,
            )
        };
        if protected == 0 {
            return Err(Fault::native("private-dacl-control"));
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>())
                .map_err(|_| Fault::at("security-attributes-size"))?,
            lpSecurityDescriptor: (&raw mut descriptor).cast(),
            bInheritHandle: 0,
        };
        let path_text = path.to_str().ok_or(Fault::at("private-path-encoding"))?;
        let name = wide(path_text)?;
        #[expect(
            unsafe_code,
            reason = "create a fresh, noninheritable private guest directory"
        )]
        // SAFETY: NUL-terminated path and all security allocations remain live.
        let created = unsafe { CreateDirectoryW(name.as_ptr(), &raw const attributes) };
        if created == 0 {
            return Err(Fault::native("private-directory"));
        }
        // The caller performs the postcreation type check within its cleanup
        // scope so an observed creation can never bypass retirement.
        Ok(())
    }

    /// Job owns all compiler descendants from the instant of process creation.
    struct Child {
        /// Owned nonbreakaway job containing the original and descendants.
        job: Handle,
        /// Owned original process handle.
        process: Handle,
        /// Owned original thread handle used for suspended admission.
        thread: Handle,
        /// Parent-only read end of compiler stdout.
        stdout: Handle,
        /// Parent-only read end of compiler stderr.
        stderr: Handle,
        /// Original child process identifier.
        pid: u32,
        /// Bounded stdout bytes observed before terminal settlement.
        out_bytes: Vec<u8>,
        /// Bounded stderr bytes observed before terminal settlement.
        err_bytes: Vec<u8>,
        /// Whether stdout reached observed EOF.
        out_eof: bool,
        /// Whether stderr reached observed EOF.
        err_eof: bool,
    }

    /// Native job and pipe ownership before child creation.
    struct Launch {
        /// Configured job retained through at-creation assignment.
        job: Handle,
        /// Inheritable child stdin read end.
        input_read: Handle,
        /// Parent stdin write end closed before child creation.
        input_write: Handle,
        /// Parent-only stdout read end.
        output_read: Handle,
        /// Inheritable child stdout write end.
        output_write: Handle,
        /// Parent-only stderr read end.
        error_read: Handle,
        /// Inheritable child stderr write end.
        error_write: Handle,
    }

    /// Attribute payload buffers retained through process creation and list deletion.
    struct AttributeValues {
        /// Exactly the three standard child handles selected for inheritance.
        inherited: [HANDLE; 3],
        /// The one configured job assigned at process creation.
        job: [HANDLE; 1],
    }

    impl Launch {
        /// Configure the unnamed nonbreakaway job and exactly three pipe pairs.
        /// # Errors
        ///
        /// Rejects job or pipe setup and mismatched effective job limits.
        fn prepare() -> Result<Self, Fault> {
            #[expect(unsafe_code, reason = "create an unnamed noninheritable job")]
            // SAFETY: Null attributes/name select a fresh unnamed job.
            let raw = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
            if raw.is_null() {
                return Err(Fault::native("create-job"));
            }
            let job = Handle::new(raw, "create-job")?;
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                | JOB_OBJECT_LIMIT_JOB_MEMORY;
            limits.BasicLimitInformation.ActiveProcessLimit = PROCESS_LIMIT;
            limits.JobMemoryLimit = JOB_MEMORY;
            let limit_bytes =
                u32::try_from(size_of_val(&limits)).map_err(|_| Fault::at("job-limit-size"))?;
            #[expect(unsafe_code, reason = "set finite nonbreakaway job limits")]
            // SAFETY: The live job and initialized ABI limit struct are valid.
            let ok = unsafe {
                SetInformationJobObject(
                    job.raw(),
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    limit_bytes,
                )
            };
            if ok == 0 {
                return Err(Fault::native("set-job-limits"));
            }
            let mut observed = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            #[expect(
                unsafe_code,
                reason = "read back actual job limits before process creation"
            )]
            // SAFETY: The live job and writable ABI struct are valid.
            let ok = unsafe {
                QueryInformationJobObject(
                    job.raw(),
                    JobObjectExtendedLimitInformation,
                    (&raw mut observed).cast(),
                    limit_bytes,
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(Fault::native("query-job-limits"));
            }
            if observed.BasicLimitInformation.LimitFlags != limits.BasicLimitInformation.LimitFlags
                || observed.BasicLimitInformation.ActiveProcessLimit != PROCESS_LIMIT
                || observed.JobMemoryLimit != JOB_MEMORY
            {
                return Err(Fault::at("job-limits-differ"));
            }
            let (input_read, input_write) = pipe()?;
            let (output_read, output_write) = pipe()?;
            let (error_read, error_write) = pipe()?;
            clear_inherit(input_write.raw())?;
            clear_inherit(output_read.raw())?;
            clear_inherit(error_read.raw())?;
            Ok(Self {
                job,
                input_read,
                input_write,
                output_read,
                output_write,
                error_read,
                error_write,
            })
        }

        /// Bind only the fixed inherited handles and job, then create the suspended child.
        ///
        /// # Errors
        ///
        /// Rejects attribute setup, changed held inputs or failed native creation.
        fn spawn_suspended(
            &self,
            list: *mut c_void,
            values: &mut AttributeValues,
            actor: &Actor,
            work: &Path,
            inputs: &mut CompileInputs,
            sources: &mut [HeldFile],
        ) -> Result<PROCESS_INFORMATION, Fault> {
            #[expect(unsafe_code, reason = "select only the three standard child handles")]
            // SAFETY: The three real inheritable handles remain live through creation.
            let ok = unsafe {
                UpdateProcThreadAttribute(
                    list,
                    0,
                    usize::try_from(PROC_THREAD_ATTRIBUTE_HANDLE_LIST)
                        .map_err(|_| Fault::at("handle-attribute-size"))?,
                    values.inherited.as_mut_ptr().cast(),
                    size_of_val(&values.inherited),
                    ptr::null_mut(),
                    ptr::null(),
                )
            };
            if ok == 0 {
                return Err(Fault::native("handle-attribute"));
            }
            #[expect(
                unsafe_code,
                reason = "assign the one retained job at process creation"
            )]
            // SAFETY: The noninheritable job handle remains live through creation.
            let ok = unsafe {
                UpdateProcThreadAttribute(
                    list,
                    0,
                    usize::try_from(PROC_THREAD_ATTRIBUTE_JOB_LIST)
                        .map_err(|_| Fault::at("job-attribute-size"))?,
                    values.job.as_mut_ptr().cast(),
                    size_of_val(&values.job),
                    ptr::null_mut(),
                    ptr::null(),
                )
            };
            if ok == 0 {
                return Err(Fault::native("job-attribute"));
            }
            require_ordinary(actor.token.raw())?;
            for file in [&mut inputs.compiler]
                .into_iter()
                .chain(inputs.references.iter_mut())
                .chain(inputs.originals.iter_mut())
                .chain(sources.iter_mut())
            {
                file.confirm("prelaunch-input")?;
            }
            let image_path = wide(&format!("{FRAMEWORK}\\csc.exe"))?;
            let mut command = wide(&format!("\"{FRAMEWORK}\\csc.exe\" {}", ARGS.join(" ")))?;
            let work_text = work.to_str().ok_or(Fault::at("work-path-encoding"))?;
            let directory = wide(work_text)?;
            let temp = work.join("temp");
            let environment = environment(&temp)?;
            let mut startup = STARTUPINFOEXW::default();
            startup.StartupInfo.cb = u32::try_from(size_of::<STARTUPINFOEXW>())
                .map_err(|_| Fault::at("startup-size"))?;
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = self.input_read.raw();
            startup.StartupInfo.hStdOutput = self.output_write.raw();
            startup.StartupInfo.hStdError = self.error_write.raw();
            startup.lpAttributeList = list;
            let mut info = PROCESS_INFORMATION::default();
            let flags = EXTENDED_STARTUPINFO_PRESENT
                | CREATE_UNICODE_ENVIRONMENT
                | CREATE_SUSPENDED
                | CREATE_NO_WINDOW;
            #[expect(
                unsafe_code,
                reason = "create fixed csc directly, suspended and job-contained"
            )]
            // SAFETY: Fixed UTF-16 buffers, environment, startup and both attribute
            // value arrays stay live through this synchronous call. The command
            // buffer is mutable as required by CreateProcessW.
            let ok = unsafe {
                CreateProcessW(
                    image_path.as_ptr(),
                    command.as_mut_ptr(),
                    ptr::null(),
                    ptr::null(),
                    1,
                    flags,
                    environment.as_ptr().cast(),
                    directory.as_ptr(),
                    &raw const startup.StartupInfo,
                    &raw mut info,
                )
            };
            if ok == 0 {
                return Err(Fault::native("create-compiler"));
            }
            Ok(info)
        }

        /// Build one two-attribute suspended child; never use post-create assignment.
        /// # Errors
        ///
        /// Rejects attribute, input, process-creation or suspended-child checks; recovery custody is recorded in the fault.
        fn create(
            mut self,
            actor: &Actor,
            work: &Path,
            inputs: &mut CompileInputs,
            sources: &mut [HeldFile],
        ) -> Result<Child, Fault> {
            self.input_write.close()?; // The child receives immediate EOF on stdin.
            let mut attribute_size = 0usize;
            #[expect(unsafe_code, reason = "size the two-entry process attribute list")]
            // SAFETY: Null list is a documented sizing call; size is writable.
            let sized = unsafe {
                InitializeProcThreadAttributeList(ptr::null_mut(), 2, 0, &raw mut attribute_size)
            };
            if sized != 0
                || Fault::native("attribute-size").code != ERROR_INSUFFICIENT_BUFFER
                || attribute_size == 0
                || attribute_size > 65_536
            {
                return Err(Fault::at("attribute-size"));
            }
            let mut storage = vec![0usize; attribute_size.div_ceil(size_of::<usize>())];
            let list = storage.as_mut_ptr().cast::<c_void>();
            #[expect(
                unsafe_code,
                reason = "initialize the aligned two-entry attribute list"
            )]
            // SAFETY: The aligned allocation has at least `attribute_size` bytes.
            let initialized =
                unsafe { InitializeProcThreadAttributeList(list, 2, 0, &raw mut attribute_size) };
            if initialized == 0 {
                return Err(Fault::native("initialize-attributes"));
            }
            let mut values = AttributeValues {
                inherited: [
                    self.input_read.raw(),
                    self.output_write.raw(),
                    self.error_write.raw(),
                ],
                job: [self.job.raw()],
            };
            let launched = self.spawn_suspended(list, &mut values, actor, work, inputs, sources);
            #[expect(unsafe_code, reason = "delete the initialized process attribute list")]
            // SAFETY: Initialization succeeded and the list is no longer in use.
            unsafe {
                DeleteProcThreadAttributeList(list);
            };
            let info = launched?;
            let process = Handle::new(info.hProcess, "created-process").map_err(|mut error| {
                error.settled = false;
                error
            })?;
            let thread = Handle::new(info.hThread, "created-thread").map_err(|mut error| {
                error.settled = false;
                error
            })?;
            let mut child = Child {
                job: self.job,
                process,
                thread,
                stdout: self.output_read,
                stderr: self.error_read,
                pid: info.dwProcessId,
                out_bytes: Vec::new(),
                err_bytes: Vec::new(),
                out_eof: false,
                err_eof: false,
            };
            let check = (|| {
                if info.dwProcessId == 0 {
                    return Err(Fault::at("created-pid"));
                }
                self.input_read.close()?;
                self.output_write.close()?;
                self.error_write.close()?;
                child.confirm_suspended(actor, &inputs.compiler)
            })();
            if let Err(mut error) = check {
                let input_closed = self.input_read.close().is_ok();
                let output_closed = self.output_write.close().is_ok();
                let error_closed = self.error_write.close().is_ok();
                let recovered = child.recover();
                let closed = child.close().is_ok();
                error.settled = recovered
                    && closed
                    && input_closed
                    && output_closed
                    && error_closed
                    && error.stage != "close-handle";
                return Err(error);
            }
            Ok(child)
        }
    }

    /// Use a fixed, minimal Unicode environment; no inherited PATH or response controls.
    /// # Errors
    ///
    /// Rejects an invalid or oversized fixed Unicode environment.
    fn environment(temp: &Path) -> Result<Vec<u16>, Fault> {
        let temp = temp.to_str().ok_or(Fault::at("temp-path-encoding"))?;
        let temp_variables = (format!("TEMP={temp}"), format!("TMP={temp}"));
        let rows = [
            "COMSPEC=C:\\Windows\\System32\\cmd.exe",
            "PATH=C:\\Windows\\System32",
            "SystemRoot=C:\\Windows",
            &temp_variables.0,
            &temp_variables.1,
            "WINDIR=C:\\Windows",
        ];
        let mut values = Vec::new();
        for row in rows {
            values.extend(std::ffi::OsStr::new(row).encode_wide());
            values.push(0);
        }
        values.push(0);
        Ok(values)
    }

    /// Make one anonymous pipe with explicit inherited/noninherited ends.
    /// # Errors
    ///
    /// Reports a native anonymous-pipe creation failure.
    fn pipe() -> Result<(Handle, Handle), Fault> {
        let attributes = SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>())
                .map_err(|_| Fault::at("pipe-attributes-size"))?,
            lpSecurityDescriptor: ptr::null_mut(),
            bInheritHandle: 1,
        };
        let mut read = ptr::null_mut();
        let mut write = ptr::null_mut();
        #[expect(unsafe_code, reason = "create one bounded redirected standard pipe")]
        // SAFETY: Both handle outputs and the attributes struct are writable/live.
        let ok = unsafe { CreatePipe(&raw mut read, &raw mut write, &raw const attributes, 4096) };
        if ok == 0 {
            return Err(Fault::native("create-pipe"));
        }
        Ok((
            Handle::new(read, "pipe-read")?,
            Handle::new(write, "pipe-write")?,
        ))
    }

    /// Keep parent-only pipe ends out of the child handle list.
    /// # Errors
    ///
    /// Reports failure to clear inheritance on a parent-only handle.
    fn clear_inherit(handle: HANDLE) -> Result<(), Fault> {
        #[expect(
            unsafe_code,
            reason = "remove inheritance from one parent-only pipe end"
        )]
        // SAFETY: The real pipe handle remains owned by Launch.
        let ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) };
        if ok == 0 {
            Err(Fault::native("clear-inherit"))
        } else {
            Ok(())
        }
    }

    impl Child {
        /// Check original membership, image and actor before first instruction.
        /// # Errors
        ///
        /// Rejects failed suspended-child job, image, token or resume checks.
        fn confirm_suspended(&mut self, actor: &Actor, compiler: &HeldFile) -> Result<(), Fault> {
            let mut member = 0;
            #[expect(
                unsafe_code,
                reason = "verify job membership while the child is suspended"
            )]
            // SAFETY: Original process and unnamed job handles remain live.
            let ok = unsafe { IsProcessInJob(self.process.raw(), self.job.raw(), &raw mut member) };
            if ok == 0 {
                return Err(Fault::native("child-job"));
            }
            if member == 0 {
                return Err(Fault::at("child-not-in-job"));
            }
            let mut image = [0u16; 1024];
            let mut length =
                u32::try_from(image.len()).map_err(|_| Fault::at("child-image-size"))?;
            #[expect(
                unsafe_code,
                reason = "observe the original suspended child image path"
            )]
            // SAFETY: The process handle and writable image buffer remain live.
            let ok = unsafe {
                QueryFullProcessImageNameW(
                    self.process.raw(),
                    0,
                    image.as_mut_ptr(),
                    &raw mut length,
                )
            };
            if ok == 0 {
                return Err(Fault::native("child-image"));
            }
            let len = usize::try_from(length).map_err(|_| Fault::at("child-image-length"))?;
            let observed =
                String::from_utf16(&image[..len]).map_err(|_| Fault::at("child-image-encoding"))?;
            if !observed
                .eq_ignore_ascii_case(compiler.path.to_str().ok_or(Fault::at("compiler-path"))?)
            {
                return Err(Fault::at("child-image-mismatch"));
            }
            actor.verify_child(self.process.raw())?;
            #[expect(
                unsafe_code,
                reason = "release exactly the original suspended compiler thread"
            )]
            // SAFETY: The original thread handle remains owned and suspended once.
            let previous = unsafe { ResumeThread(self.thread.raw()) };
            if previous == u32::MAX {
                return Err(Fault::native("resume-compiler"));
            }
            if previous != 1 {
                return Err(Fault::at("resume-count"));
            }
            Ok(())
        }

        /// Poll original exit, descendants and two pipes without an unbounded read.
        /// # Errors
        ///
        /// Reports process, job or pipe observation failures and the bounded deadline.
        fn observe(
            &mut self,
            deadline: Instant,
            recovering: bool,
        ) -> Result<(u32, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION), Fault> {
            loop {
                if Instant::now() >= deadline {
                    return Err(Fault::at("work-timeout"));
                }
                self.pump(recovering)?;
                let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
                #[expect(unsafe_code, reason = "query actual job process-tree accounting")]
                // SAFETY: The job remains live and the ABI output is writable.
                let queried = unsafe {
                    QueryInformationJobObject(
                        self.job.raw(),
                        JobObjectBasicAccountingInformation,
                        (&raw mut accounting).cast(),
                        u32::try_from(size_of_val(&accounting))
                            .map_err(|_| Fault::at("accounting-size"))?,
                        ptr::null_mut(),
                    )
                };
                if queried == 0 {
                    return Err(Fault::native("job-accounting"));
                }
                #[expect(
                    unsafe_code,
                    reason = "poll original process termination without blocking past the deadline"
                )]
                // SAFETY: The original process handle remains live.
                let waited = unsafe { WaitForSingleObject(self.process.raw(), 0) };
                if waited == WAIT_FAILED {
                    return Err(Fault::native("wait-original"));
                }
                if waited != WAIT_TIMEOUT && waited != WAIT_OBJECT_0 {
                    return Err(Fault::at("wait-original-result"));
                }
                let terminal: Option<(u32, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION)> = if waited
                    == WAIT_OBJECT_0
                    && accounting.ActiveProcesses == 0
                    && self.out_eof
                    && self.err_eof
                {
                    let mut exit = 0u32;
                    #[expect(
                        unsafe_code,
                        reason = "read exit only after the original process is signaled"
                    )]
                    // SAFETY: Process handle remains live; exit output is writable.
                    let read = unsafe { GetExitCodeProcess(self.process.raw(), &raw mut exit) };
                    if read == 0 {
                        return Err(Fault::native("compiler-exit"));
                    }
                    Some((exit, accounting))
                } else {
                    None
                };
                match settle_before(terminal, Instant::now(), deadline) {
                    Settlement::Complete(terminal) => return Ok(terminal),
                    Settlement::Expired => return Err(Fault::at("work-timeout")),
                    Settlement::Pending(remaining) => {
                        thread::sleep(remaining.min(Duration::from_millis(10)));
                    }
                }
            }
        }

        /// Drain only presently available bytes; a broken pipe is observed EOF.
        /// # Errors
        ///
        /// Reports a failed or over-budget stdout or stderr read.
        fn pump(&mut self, recovering: bool) -> Result<(), Fault> {
            pump_one(
                &self.stdout,
                &mut self.out_bytes,
                &mut self.out_eof,
                recovering,
            )?;
            pump_one(
                &self.stderr,
                &mut self.err_bytes,
                &mut self.err_eof,
                recovering,
            )
        }

        /// Request forced stop, then independently establish terminal settlement.
        fn recover(&mut self) -> bool {
            #[expect(
                unsafe_code,
                reason = "request forced termination of all job descendants"
            )]
            // SAFETY: The job remains owned and was never handed to the child.
            let stopped = unsafe { TerminateJobObject(self.job.raw(), 1) };
            if stopped == 0 {
                #[expect(
                    unsafe_code,
                    reason = "stop the suspended original if job termination failed"
                )]
                // SAFETY: The original process handle remains owned.
                let _original = unsafe { TerminateProcess(self.process.raw(), 1) };
            }
            self.observe(Instant::now() + RETIRE, true).is_ok()
        }

        /// Count all kernel handle closes before reporting a clean result.
        /// # Errors
        ///
        /// Reports a failed native close and leaves custody unsettled.
        fn close(mut self) -> Result<(), Fault> {
            let mut first = None;
            for handle in [
                &mut self.thread,
                &mut self.process,
                &mut self.stdout,
                &mut self.stderr,
                &mut self.job,
            ] {
                if let Err(error) = handle.close() {
                    first.get_or_insert(error);
                }
            }
            first.map_or(Ok(()), |mut error| {
                // A failed close leaves kernel custody unconfirmed even after
                // process and pipe settlement; retain scratch for recovery.
                error.settled = false;
                Err(error)
            })
        }
    }

    /// Poll one parent-only anonymous pipe and enforce its total byte budget.
    /// # Errors
    ///
    /// Reports a failed or over-budget read of one child pipe.
    fn pump_one(
        handle: &Handle,
        bytes: &mut Vec<u8>,
        eof: &mut bool,
        recovering: bool,
    ) -> Result<(), Fault> {
        if *eof {
            return Ok(());
        }
        let mut available = 0u32;
        #[expect(unsafe_code, reason = "query currently readable diagnostic pipe bytes")]
        // SAFETY: The pipe read handle remains live and output is writable.
        let peek = unsafe {
            PeekNamedPipe(
                handle.raw(),
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                &raw mut available,
                ptr::null_mut(),
            )
        };
        if peek == 0 {
            let error = Fault::native("peek-stream");
            if error.code == ERROR_BROKEN_PIPE {
                *eof = true;
                return Ok(());
            }
            return Err(error);
        }
        if available == 0 {
            return Ok(());
        }
        let capacity = MAX_STREAM.saturating_sub(bytes.len());
        if capacity == 0 && !recovering {
            return Err(Fault::at("stream-limit"));
        }
        let count = usize::try_from(available)
            .map_err(|_| Fault::at("stream-size"))?
            .min(if recovering { 4096 } else { capacity })
            .min(4096);
        let mut chunk = [0u8; 4096];
        let mut actual = 0u32;
        #[expect(
            unsafe_code,
            reason = "read only previously available diagnostic bytes"
        )]
        // SAFETY: No other reader consumes this pipe; chunk and count are valid.
        let read = unsafe {
            windows_sys::Win32::Storage::FileSystem::ReadFile(
                handle.raw(),
                chunk.as_mut_ptr(),
                u32::try_from(count).map_err(|_| Fault::at("stream-count"))?,
                &raw mut actual,
                ptr::null_mut(),
            )
        };
        if read == 0 {
            let error = Fault::native("read-stream");
            if error.code == ERROR_BROKEN_PIPE {
                *eof = true;
                return Ok(());
            }
            return Err(error);
        }
        if !recovering {
            bytes.extend_from_slice(
                &chunk[..usize::try_from(actual).map_err(|_| Fault::at("stream-read-size"))?],
            );
        }
        Ok(())
    }

    /// A terminal receipt never claims independently pinned DLL admission.
    struct Receipt {
        /// Canonical run UUID.
        run: String,
        /// Observed held compiler SHA-256.
        compiler: String,
        /// Observed held framework-reference SHA-256 digests.
        references: [String; 4],
        /// Observed staged source SHA-256 digests.
        sources: [String; 4],
        /// Observed transferred DLL size.
        dll_size: usize,
        /// Observed transferred DLL SHA-256.
        dll_sha256: String,
        /// Observed stdout byte count.
        stdout_size: usize,
        /// SHA-256 of bounded stdout bytes.
        stdout_sha256: String,
        /// Observed stderr byte count.
        stderr_size: usize,
        /// SHA-256 of bounded stderr bytes.
        stderr_sha256: String,
        /// Original compiler process identifier.
        pid: u32,
        /// Observed total processes assigned to the job.
        total_processes: u32,
    }

    impl Receipt {
        /// Render only fixed labels, digest hex, UUID and numeric observations.
        fn json(&self) -> String {
            format!(
                concat!(
                    "{{\"schema\":1,\"status\":\"OutputObservedOnly\",\"run\":\"{}\",",
                    "\"compiler_sha256\":\"{}\",\"reference_sha256\":[\"{}\",\"{}\",\"{}\",\"{}\"],",
                    "\"source_sha256\":[\"{}\",\"{}\",\"{}\",\"{}\"],",
                    "\"command\":\"fixed-prestart-helper-v1\",\"original_pid\":{},\"total_processes\":{},",
                    "\"job_active_processes\":0,\"job_limit_terminations\":0,\"exit_code\":0,",
                    "\"stdout_bytes\":{},\"stdout_sha256\":\"{}\",\"stderr_bytes\":{},\"stderr_sha256\":\"{}\",",
                    "\"dll_bytes\":{},\"dll_sha256\":\"{}\",\"native_execution\":true,",
                    "\"independent_output_pin\":false,\"terminal_handles_closed\":true}}\n"
                ),
                self.run,
                self.compiler,
                self.references[0],
                self.references[1],
                self.references[2],
                self.references[3],
                self.sources[0],
                self.sources[1],
                self.sources[2],
                self.sources[3],
                self.pid,
                self.total_processes,
                self.stdout_size,
                self.stdout_sha256,
                self.stderr_size,
                self.stderr_sha256,
                self.dll_size,
                self.dll_sha256
            )
        }
    }

    /// Write exactly one bounded receipt into the initially empty output share.
    /// # Errors
    ///
    /// Rejects an oversized receipt or reports file creation, write or sync failure.
    fn write_receipt(path: &Path, body: &str) -> Result<(), Fault> {
        if body.len() > 8192 {
            return Err(Fault::at("receipt-size"));
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(path)
            .map_err(|e| Fault::io("create-receipt", &e))?;
        file.write_all(body.as_bytes())
            .map_err(|e| Fault::io("write-receipt", &e))?;
        file.sync_all().map_err(|e| Fault::io("sync-receipt", &e))
    }

    /// Held admitted originals and Framework files for one compiler attempt.
    struct CompileInputs {
        /// Four held source files pinned before private effects.
        originals: Vec<HeldFile>,
        /// Held Framework64 compiler image.
        compiler: HeldFile,
        /// Four held Framework64 reference assemblies.
        references: Vec<HeldFile>,
    }

    /// Admit all fixed shares, parents, source pins and Framework files before effects.
    ///
    /// # Errors
    ///
    /// Rejects wrong inventory, unsafe paths or ACLs, and unavailable or changed inputs.
    fn admit_fixed_inputs(actor_sid: PSID) -> Result<CompileInputs, Fault> {
        let input = Path::new(INPUT);
        let output = Path::new(OUTPUT);
        let source_input = input.join("source");
        direct_directory(input, "input-share")?;
        direct_directory(&source_input, "input-source")?;
        direct_directory(output, "output-share")?;
        require_protected_acl(input, actor_sid, AclControlRequirement::Protected)?;
        require_protected_acl(
            &source_input,
            actor_sid,
            AclControlRequirement::InheritanceAllowed,
        )?;
        require_protected_acl(output, actor_sid, AclControlRequirement::Protected)?;
        exact_names(input, &["source"], "input-inventory")?;
        exact_names(&source_input, &SOURCES.map(|row| row.0), "source-inventory")?;
        exact_names(output, &[], "output-not-empty")?;
        let parent = Path::new(PRIVATE_PARENT);
        direct_directory(Path::new(r"C:\ProgramData"), "program-data")?;
        direct_directory(Path::new(r"C:\ProgramData\NevroTick"), "nevrotick-parent")?;
        direct_directory(parent, "private-parent")?;
        require_protected_acl(
            Path::new(r"C:\ProgramData\NevroTick"),
            actor_sid,
            AclControlRequirement::Protected,
        )?;
        require_protected_acl(parent, actor_sid, AclControlRequirement::Protected)?;
        let mut originals = Vec::with_capacity(4);
        for (name, expected) in SOURCES {
            let path = source_input.join(name);
            require_protected_acl(&path, actor_sid, AclControlRequirement::InheritanceAllowed)?;
            let original = HeldFile::open(path, MAX_SOURCE, "source-input")?;
            if original.digest != expected {
                return Err(Fault::at("source-pin"));
            }
            originals.push(original);
        }
        let compiler = HeldFile::open(
            Path::new(FRAMEWORK).join("csc.exe"),
            MAX_SYSTEM_FILE,
            "compiler-image",
        )?;
        let mut references = Vec::with_capacity(4);
        for name in REFERENCES {
            references.push(HeldFile::open(
                Path::new(FRAMEWORK).join(name),
                MAX_SYSTEM_FILE,
                "compiler-reference",
            )?);
        }
        Ok(CompileInputs {
            originals,
            compiler,
            references,
        })
    }

    /// Make and verify the private source, output and temporary tree.
    ///
    /// # Errors
    ///
    /// Reports failed private directory creation, ACL, exact inventory or source pin checks.
    fn stage_private_sources(
        work: &Path,
        actor_sid: PSID,
        originals: &[HeldFile],
    ) -> Result<(PathBuf, Vec<HeldFile>), Fault> {
        direct_directory(work, "private-directory-type")?;
        let source = work.join("source");
        let private_output = work.join("output");
        let temp = work.join("temp");
        create_private_dir(&source, actor_sid)?;
        direct_directory(&source, "private-directory-type")?;
        create_private_dir(&private_output, actor_sid)?;
        direct_directory(&private_output, "private-directory-type")?;
        create_private_dir(&temp, actor_sid)?;
        direct_directory(&temp, "private-directory-type")?;
        require_protected_acl(work, actor_sid, AclControlRequirement::InheritanceAllowed)?;
        require_protected_acl(
            &source,
            actor_sid,
            AclControlRequirement::InheritanceAllowed,
        )?;
        require_protected_acl(
            &private_output,
            actor_sid,
            AclControlRequirement::InheritanceAllowed,
        )?;
        require_protected_acl(&temp, actor_sid, AclControlRequirement::InheritanceAllowed)?;
        let mut staged = Vec::with_capacity(4);
        for ((name, expected), original) in SOURCES.into_iter().zip(originals.iter()) {
            let target = source.join(name);
            let mut writer = OpenOptions::new()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(&target)
                .map_err(|e| Fault::io("stage-source", &e))?;
            writer
                .write_all(&original.bytes)
                .map_err(|e| Fault::io("stage-source", &e))?;
            writer
                .sync_all()
                .map_err(|e| Fault::io("stage-source", &e))?;
            drop(writer);
            require_protected_acl(
                &target,
                actor_sid,
                AclControlRequirement::InheritanceAllowed,
            )?;
            let held = HeldFile::open(target, MAX_SOURCE, "staged-source")?;
            if held.digest != expected || held.bytes != original.bytes {
                return Err(Fault::at("staged-source-pin"));
            }
            staged.push(held);
        }
        exact_names(&source, &SOURCES.map(|row| row.0), "staged-inventory")?;
        exact_names(&private_output, &[], "private-output-not-empty")?;
        Ok((private_output, staged))
    }

    /// Copy the held candidate DLL to the fixed share and read it back.
    ///
    /// # Errors
    ///
    /// Reports a changed DLL, failed transfer or differing readback.
    fn transfer_dll(output: &Path, dll: &mut HeldFile) -> Result<(), Fault> {
        dll.confirm("transfer-dll")?;
        let transfer = output.join(DLL);
        let mut transferred = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(&transfer)
            .map_err(|e| Fault::io("create-transfer", &e))?;
        transferred
            .write_all(&dll.bytes)
            .map_err(|e| Fault::io("write-transfer", &e))?;
        transferred
            .sync_all()
            .map_err(|e| Fault::io("sync-transfer", &e))?;
        drop(transferred);
        let copy = HeldFile::open(transfer, MAX_DLL, "transfer-readback")?;
        if copy.bytes != dll.bytes || copy.digest != dll.digest {
            return Err(Fault::at("transfer-differ"));
        }
        Ok(())
    }

    /// Complete a fixed compiler attempt after all input and output admission.
    ///
    /// # Errors
    ///
    /// Reports failed compile, transfer or retirement with native custody status.
    fn execute(
        run: &RunId,
        actor: &Actor,
        actor_sid: PSID,
        mut inputs: CompileInputs,
    ) -> Result<Receipt, Fault> {
        let output = Path::new(OUTPUT);
        let work = Path::new(PRIVATE_PARENT).join(run.text());
        create_private_dir(&work, actor_sid)?;
        let result = (|| {
            let (private_output, mut staged) =
                stage_private_sources(&work, actor_sid, &inputs.originals)?;
            let mut child = Launch::prepare()?.create(actor, &work, &mut inputs, &mut staged)?;
            let observed = child.observe(Instant::now() + WORK, false);
            let (exit, accounting) = match observed {
                Ok(value) => value,
                Err(mut error) => {
                    let recovered = child.recover();
                    let closed = child.close().is_ok();
                    error.settled = recovered && closed;
                    return Err(error);
                }
            };
            let prepared = (|| {
                if exit != 0 || accounting.TotalTerminatedProcesses != 0 {
                    return Err(Fault::at("compiler-failed"));
                }
                for file in [&mut inputs.compiler]
                    .into_iter()
                    .chain(inputs.references.iter_mut())
                    .chain(inputs.originals.iter_mut())
                    .chain(staged.iter_mut())
                {
                    file.confirm("postbuild-input")?;
                }
                exact_names(&private_output, &[DLL], "compiled-inventory")?;
                let mut dll = HeldFile::open(private_output.join(DLL), MAX_DLL, "compiled-dll")?;
                dll.confirm("compiled-dll")?;
                let receipt = Receipt {
                    run: run.text().to_owned(),
                    compiler: inputs.compiler.digest.clone(),
                    references: std::array::from_fn(|index| {
                        inputs.references[index].digest.clone()
                    }),
                    sources: std::array::from_fn(|index| staged[index].digest.clone()),
                    dll_size: dll.bytes.len(),
                    dll_sha256: dll.digest.clone(),
                    stdout_size: child.out_bytes.len(),
                    stdout_sha256: hash_hex(&child.out_bytes)?,
                    stderr_size: child.err_bytes.len(),
                    stderr_sha256: hash_hex(&child.err_bytes)?,
                    pid: child.pid,
                    total_processes: accounting.TotalProcesses,
                };
                Ok((dll, receipt))
            })();
            let closed = child.close();
            let (mut dll, receipt) = match (prepared, closed) {
                (Ok(result), Ok(())) => result,
                (Err(mut error), Ok(())) => {
                    error.settled = true;
                    return Err(error);
                }
                (Ok(_), Err(error)) => return Err(error),
                (Err(mut error), Err(_)) => {
                    error.settled = false;
                    return Err(error);
                }
            };
            transfer_dll(output, &mut dll)?;
            Ok(receipt)
        })();
        // A confirmed terminal job permits the owner's private scratch cleanup.
        // Incomplete native settlement leaves scratch for external recovery.
        match result {
            Ok(receipt) => {
                fs::remove_dir_all(&work).map_err(|e| {
                    let mut error = Fault::io("retire-work", &e);
                    error.settled = false;
                    error
                })?;
                Ok(receipt)
            }
            Err(mut error) => {
                if error.settled && fs::remove_dir_all(&work).is_err() {
                    error.settled = false;
                }
                Err(error)
            }
        }
    }

    /// Run once; only admitted output may receive a terminal receipt.
    pub(super) fn run(run: &RunId) -> std::process::ExitCode {
        let actor = match Actor::current() {
            Ok(actor) => actor,
            Err(error) => {
                eprintln!("prestart-compiler-owner:{}:{}", error.stage, error.code);
                return std::process::ExitCode::FAILURE;
            }
        };
        let admitted = actor
            .user_sid()
            .and_then(|actor_sid| admit_fixed_inputs(actor_sid).map(|inputs| (actor_sid, inputs)));
        let (actor_sid, inputs) = match admitted {
            Ok(admitted) => admitted,
            Err(error) => {
                eprintln!("prestart-compiler-owner:{}:{}", error.stage, error.code);
                return std::process::ExitCode::FAILURE;
            }
        };
        let output = Path::new(OUTPUT);
        let result = execute(run, &actor, actor_sid, inputs);
        match result {
            Ok(receipt) => {
                match write_receipt(&Path::new(OUTPUT).join("receipt.json"), &receipt.json()) {
                    Ok(()) => std::process::ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("prestart-compiler-owner:{}:{}", error.stage, error.code);
                        std::process::ExitCode::FAILURE
                    }
                }
            }
            Err(error) => {
                eprintln!("prestart-compiler-owner:{}:{}", error.stage, error.code);
                let status = if error.settled {
                    "Refused"
                } else {
                    "IncompleteCleanup"
                };
                let body = format!(
                    "{{\"schema\":1,\"status\":\"{status}\",\"run\":\"{}\",\"stage\":\"{}\",\"win32\":{},\"independent_output_pin\":false}}\n",
                    run.text(),
                    error.stage,
                    error.code
                );
                let _failure_receipt = write_receipt(&output.join("receipt.json"), &body);
                std::process::ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
/// Portable controls for command-line admission and the work observation cutoff.
mod tests {
    use super::{Duration, Instant, RunId, Settlement, settle_before};

    /// Successful terminal observations must close strictly within the work budget.
    ///
    /// # Panics
    ///
    /// Panics on acceptance at or past the cutoff, or on loss of a valid report.
    #[test]
    fn original_cutoff_precedes_completed_compiler_observation() {
        let before: Instant = Instant::now();
        let tick: Duration = Duration::from_nanos(1);
        let deadline: Instant = before + tick;
        let after: Instant = deadline + tick;
        let terminal: (u32, u32) = (0, 2);
        assert_eq!(
            settle_before(Some(terminal), before, deadline),
            Settlement::Complete(terminal)
        );
        assert_eq!(
            settle_before(None::<(u32, u32)>, before, deadline),
            Settlement::Pending(tick)
        );
        for observed_at in [deadline, after] {
            assert_eq!(
                settle_before(Some(terminal), observed_at, deadline),
                Settlement::Expired
            );
            assert_eq!(
                settle_before(None::<(u32, u32)>, observed_at, deadline),
                Settlement::Expired
            );
        }
    }

    /// One canonical run is accepted; paths, nil, case and extra syntax fail.
    #[test]
    /// # Panics
    ///
    /// Panics if canonical admission accepts an invalid run or rejects the valid control.
    fn canonical_run_id_only() {
        assert!(RunId::parse("24b56a8b-c025-4725-9d52-7dd49b6241fb").is_some());
        for candidate in [
            "00000000-0000-0000-0000-000000000000",
            "24B56A8B-c025-4725-9d52-7dd49b6241fb",
            "24b56a8b-c025-4725-9d52-7dd49b6241fb/other",
            "--output=C:\\other",
            "24b56a8bc02547259d527dd49b6241fb",
        ] {
            assert!(RunId::parse(candidate).is_none(), "{candidate}");
        }
    }
}
