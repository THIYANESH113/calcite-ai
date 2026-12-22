//! `calcite-verify` checks the Calcite public distribution without touching the network.
//!
//! Commands:
//!   calcite-verify check [--root <dir>]
//!   calcite-verify gguf <quant> <file.gguf> [--root <dir>]

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const EXPECTED_SCHEMA: &str = "calcite-distribution/3.0";
const EXPECTED_BRAND: &str = "Calcite";
const EXPECTED_ORIGIN: &str = "https://calcite-ai.site";
const MANIFEST_PATH: &str = "dist/manifest.json";
const MANIFEST_MIRROR_PATH: &str = "downloads/manifest.json";
const CHECKSUMS_PATH: &str = "SHA256SUMS";
const EXPECTED_QUANT_IDS: [&str; 6] = ["q2", "q3", "q4", "q5", "q6", "q8"];
const GGUF_MAGIC: &[u8; 4] = b"GGUF";

#[derive(Debug, Deserialize)]
struct Manifest {
    schema: String,
    version: String,
    brand: String,
    origin: String,
    num_ctx: u64,
    bootstrap: BTreeMap<String, Bootstrap>,
    quants: Vec<Quant>,
    files: BTreeMap<String, FileMeta>,
}

#[derive(Debug, Deserialize)]
struct Bootstrap {
    windows: String,
    posix: String,
}

#[derive(Debug, Deserialize)]
struct Quant {
    id: String,
    tag: String,
    ident: String,
    file: String,
    bytes: u64,
    url: String,
    installer: InstallerPaths,
}

#[derive(Debug, Deserialize)]
struct InstallerPaths {
    windows: String,
    posix: String,
}

#[derive(Debug, Deserialize)]
struct FileMeta {
    platform: String,
    quant: String,
    tag: String,
    bytes: u64,
    sha256: String,
}

#[derive(Debug, Default)]
struct Report {
    notes: Vec<String>,
    errors: Vec<String>,
}

impl Report {
    fn ok(&mut self, message: impl Into<String>) {
        self.notes.push(message.into());
    }

    fn error(&mut self, message: impl Into<String>) {
        self.errors.push(message.into());
    }
}

enum CliError {
    Usage(String),
    Checks(Vec<String>),
    Io(String),
}

fn main() -> ExitCode {
    match dispatch(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Checks(errors)) => {
            for error in errors {
                eprintln!("error   {error}");
            }
            ExitCode::from(1)
        }
        Err(CliError::Usage(message)) => {
            eprintln!("error   {message}\n");
            print_help();
            ExitCode::from(2)
        }
        Err(CliError::Io(message)) => {
            eprintln!("error   {message}");
            ExitCode::from(2)
        }
    }
}

fn dispatch(args: Vec<String>) -> Result<(), CliError> {
    let mut root =
        env::current_dir().map_err(|e| CliError::Io(format!("current directory: {e}")))?;
    let mut rest = Vec::new();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--root" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| CliError::Usage("--root requires a directory".to_string()))?;
                root = PathBuf::from(value);
            }
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-V" | "--version" => {
                println!("calcite-verify {VERSION}");
                return Ok(());
            }
            "--" => {
                rest.extend_from_slice(&args[index + 1..]);
                break;
            }
            other => rest.push(other.to_string()),
        }
        index += 1;
    }

    match rest.first().map(String::as_str) {
        None => finish(verify_distribution(&root)),
        Some("check") => {
            if rest.len() != 1 {
                return Err(CliError::Usage(
                    "check takes no positional arguments".to_string(),
                ));
            }
            finish(verify_distribution(&root))
        }
        Some("gguf") => {
            if rest.len() != 3 {
                return Err(CliError::Usage(
                    "gguf requires a quant id and a path to a .gguf file".to_string(),
                ));
            }
            finish(verify_gguf(&root, &rest[1], Path::new(&rest[2])))
        }
        Some(other) => Err(CliError::Usage(format!("unknown command '{other}'"))),
    }
}

fn finish(report: Report) -> Result<(), CliError> {
    for note in &report.notes {
        println!("ok      {note}");
    }
    if report.errors.is_empty() {
        Ok(())
    } else {
        Err(CliError::Checks(report.errors))
    }
}

fn print_help() {
    println!(
        "calcite-verify {VERSION}
Verify the Calcite distribution manifest, installer checksums and GGUF headers.

USAGE:
    calcite-verify [check] [--root <dir>]
    calcite-verify gguf <quant> <file.gguf> [--root <dir>]

COMMANDS:
    check     Verify manifest mirrors, installer sizes and SHA-256 values. Default.
    gguf      Verify a GGUF's exact byte count and magic against a quant entry.

OPTIONS:
    --root <dir>    Repository root (defaults to the current directory)
    -h, --help      Show this help
    -V, --version   Show the version"
    );
}

fn load_manifest(root: &Path, report: &mut Report) -> Option<Manifest> {
    let path = root.join(MANIFEST_PATH);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            report.error(format!("{}: {error}", path.display()));
            return None;
        }
    };

    match serde_json::from_slice(&bytes) {
        Ok(manifest) => Some(manifest),
        Err(error) => {
            report.error(format!("{}: invalid JSON: {error}", path.display()));
            None
        }
    }
}

fn verify_distribution(root: &Path) -> Report {
    let mut report = Report::default();
    let Some(manifest) = load_manifest(root, &mut report) else {
        return report;
    };

    verify_manifest_bytes(root, &mut report);
    verify_metadata(&manifest, &mut report);
    verify_quants(&manifest, &mut report);
    verify_files(root, &manifest, &mut report);
    verify_checksums_file(root, &manifest, &mut report);

    if report.errors.is_empty() {
        report.ok(format!(
            "distribution {} verified ({} installers, {} quants)",
            manifest.version,
            manifest.files.len(),
            manifest.quants.len()
        ));
    }
    report
}

fn verify_manifest_bytes(root: &Path, report: &mut Report) {
    let primary = match fs::read(root.join(MANIFEST_PATH)) {
        Ok(bytes) => bytes,
        Err(error) => {
            report.error(format!("{MANIFEST_PATH}: {error}"));
            return;
        }
    };
    match fs::read(root.join(MANIFEST_MIRROR_PATH)) {
        Ok(mirror) if mirror == primary => {
            report.ok(format!(
                "{MANIFEST_MIRROR_PATH} is identical to {MANIFEST_PATH}"
            ));
        }
        Ok(_) => report.error(format!(
            "{MANIFEST_MIRROR_PATH} differs from {MANIFEST_PATH}"
        )),
        Err(error) => report.error(format!("{MANIFEST_MIRROR_PATH}: {error}")),
    }
}

fn verify_metadata(manifest: &Manifest, report: &mut Report) {
    if manifest.schema != EXPECTED_SCHEMA {
        report.error(format!(
            "manifest schema is {:?}, expected {EXPECTED_SCHEMA:?}",
            manifest.schema
        ));
    }
    if manifest.brand != EXPECTED_BRAND {
        report.error(format!(
            "manifest brand is {:?}, expected {EXPECTED_BRAND:?}",
            manifest.brand
        ));
    }
    if manifest.origin != EXPECTED_ORIGIN {
        report.error(format!(
            "manifest origin is {:?}, expected {EXPECTED_ORIGIN:?}",
            manifest.origin
        ));
    }
    if manifest.version.trim().is_empty() {
        report.error("manifest version is empty");
    }
    if manifest.num_ctx == 0 {
        report.error("manifest num_ctx must be positive");
    }
}

fn verify_quants(manifest: &Manifest, report: &mut Report) {
    let mut seen_ids = BTreeSet::new();
    let mut seen_tags = BTreeSet::new();
    let mut seen_ggufs = BTreeSet::new();
    let mut expected_installers: BTreeMap<String, String> = BTreeMap::new();

    for quant in &manifest.quants {
        if !seen_ids.insert(quant.id.clone()) {
            report.error(format!("duplicate quant id {:?}", quant.id));
        }
        if quant.tag != format!("calcite:{}", quant.id) {
            report.error(format!(
                "quant {} has tag {:?}, expected {:?}",
                quant.id,
                quant.tag,
                format!("calcite:{}", quant.id)
            ));
        }
        if !seen_tags.insert(quant.tag.clone()) {
            report.error(format!("duplicate tag {:?}", quant.tag));
        }
        if !seen_ggufs.insert(quant.file.clone()) {
            report.error(format!("duplicate GGUF file {:?}", quant.file));
        }
        if quant.file != format!("calcite-11b-{}.gguf", quant.ident) {
            report.error(format!(
                "quant {} file {:?} does not match ident {:?}",
                quant.id, quant.file, quant.ident
            ));
        }
        if quant.bytes == 0 {
            report.error(format!("quant {} has zero byte count", quant.id));
        }
        if !quant.url.starts_with("https://") {
            report.error(format!(
                "quant {} URL must use HTTPS, got {:?}",
                quant.id, quant.url
            ));
        }

        let expected_windows = format!("install/install-windows-{}.ps1", quant.id);
        let expected_posix = format!("install/install-posix-{}.sh", quant.id);
        if quant.installer.windows != expected_windows {
            report.error(format!(
                "quant {} Windows installer is {:?}, expected {:?}",
                quant.id, quant.installer.windows, expected_windows
            ));
        }
        if quant.installer.posix != expected_posix {
            report.error(format!(
                "quant {} POSIX installer is {:?}, expected {:?}",
                quant.id, quant.installer.posix, expected_posix
            ));
        }

        for (path, platform) in [
            (&quant.installer.windows, "windows"),
            (&quant.installer.posix, "posix"),
        ] {
            if !is_safe_relative(path) {
                report.error(format!(
                    "quant {} installer path {path:?} is not a safe relative path",
                    quant.id
                ));
            }
            expected_installers.insert(path.clone(), platform.to_string());
            match manifest.files.get(path) {
                Some(meta) => {
                    if meta.platform != platform {
                        report.error(format!(
                            "{path}: platform {:?}, expected {platform:?}",
                            meta.platform
                        ));
                    }
                    if meta.quant != quant.id {
                        report.error(format!(
                            "{path}: quant {:?}, expected {:?}",
                            meta.quant, quant.id
                        ));
                    }
                    if meta.tag != quant.tag {
                        report.error(format!(
                            "{path}: tag {:?}, expected {:?}",
                            meta.tag, quant.tag
                        ));
                    }
                    if !is_sha256_hex(&meta.sha256) {
                        report.error(format!("{path}: sha256 is not 64 lowercase hex characters"));
                    }
                    if meta.bytes == 0 {
                        report.error(format!("{path}: byte count must be positive"));
                    }
                }
                None => report.error(format!(
                    "quant {} references installer {path:?}, missing from manifest files",
                    quant.id
                )),
            }
        }

        match manifest.bootstrap.get(&quant.id) {
            Some(bootstrap) => {
                if !bootstrap.windows.contains(&quant.installer.windows) {
                    report.error(format!(
                        "bootstrap.{} windows line does not reference {:?}",
                        quant.id, quant.installer.windows
                    ));
                }
                if !bootstrap.posix.contains(&quant.installer.posix) {
                    report.error(format!(
                        "bootstrap.{} posix line does not reference {:?}",
                        quant.id, quant.installer.posix
                    ));
                }
            }
            None => report.error(format!("bootstrap is missing quant {}", quant.id)),
        }
    }

    for id in manifest.bootstrap.keys() {
        if !seen_ids.contains(id) {
            report.error(format!("bootstrap references unknown quant {id:?}"));
        }
    }

    let expected_ids: BTreeSet<String> = EXPECTED_QUANT_IDS
        .iter()
        .map(|id| (*id).to_string())
        .collect();
    if seen_ids != expected_ids {
        report.error(format!(
            "quant ids are {:?}, expected {:?}",
            seen_ids, expected_ids
        ));
    }

    let manifest_paths: BTreeSet<String> = manifest.files.keys().cloned().collect();
    let expected_paths: BTreeSet<String> = expected_installers.keys().cloned().collect();
    if manifest_paths != expected_paths {
        let missing: Vec<_> = expected_paths
            .difference(&manifest_paths)
            .cloned()
            .collect();
        let extra: Vec<_> = manifest_paths
            .difference(&expected_paths)
            .cloned()
            .collect();
        if !missing.is_empty() {
            report.error(format!(
                "manifest files missing installer entries: {}",
                missing.join(", ")
            ));
        }
        if !extra.is_empty() {
            report.error(format!(
                "manifest files contains unexpected entries: {}",
                extra.join(", ")
            ));
        }
    }
}

fn verify_files(root: &Path, manifest: &Manifest, report: &mut Report) {
    let mut verified = 0usize;
    for (relative, meta) in &manifest.files {
        if !is_safe_relative(relative) {
            report.error(format!(
                "manifest file path {relative:?} is not a safe relative path"
            ));
            continue;
        }
        let path = root.join(relative);
        match sha256_file(&path) {
            Ok((bytes, digest)) => {
                let mut clean = true;
                if bytes != meta.bytes {
                    report.error(format!(
                        "{relative}: size {bytes} bytes differs from manifest {}",
                        meta.bytes
                    ));
                    clean = false;
                }
                if digest != meta.sha256.to_ascii_lowercase() {
                    report.error(format!(
                        "{relative}: sha256 {digest} differs from manifest {}",
                        meta.sha256
                    ));
                    clean = false;
                }
                if clean {
                    verified += 1;
                }
            }
            Err(error) => report.error(format!("{relative}: {error}")),
        }
    }
    if verified == manifest.files.len() && !manifest.files.is_empty() {
        report.ok(format!(
            "all {} installer sizes and SHA-256 digests match the manifest",
            verified
        ));
    }
}

fn verify_checksums_file(root: &Path, manifest: &Manifest, report: &mut Report) {
    let path = root.join(CHECKSUMS_PATH);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            report.error(format!("{CHECKSUMS_PATH}: {error}"));
            return;
        }
    };
    let sums = match parse_sha256sums(&text) {
        Ok(sums) => sums,
        Err(error) => {
            report.error(format!("{CHECKSUMS_PATH}: {error}"));
            return;
        }
    };
    let expected: BTreeMap<String, String> = manifest
        .files
        .iter()
        .map(|(path, meta)| (path.clone(), meta.sha256.to_ascii_lowercase()))
        .collect();
    if sums == expected {
        report.ok(format!(
            "{CHECKSUMS_PATH} matches the manifest ({} installers)",
            sums.len()
        ));
    } else {
        for (path, digest) in &expected {
            match sums.get(path) {
                Some(actual) if actual == digest => {}
                Some(actual) => report.error(format!(
                    "{CHECKSUMS_PATH}: {path} sha256 {actual} differs from manifest {digest}"
                )),
                None => report.error(format!("{CHECKSUMS_PATH}: missing entry for {path}")),
            }
        }
        for path in sums.keys() {
            if !expected.contains_key(path) {
                report.error(format!("{CHECKSUMS_PATH}: unexpected entry for {path}"));
            }
        }
    }
}

fn verify_gguf(root: &Path, quant_query: &str, gguf_path: &Path) -> Report {
    let mut report = Report::default();
    let Some(manifest) = load_manifest(root, &mut report) else {
        return report;
    };
    let quant = manifest
        .quants
        .iter()
        .find(|q| q.id == quant_query || q.tag == quant_query);
    let Some(quant) = quant else {
        let available: Vec<String> = manifest
            .quants
            .iter()
            .map(|q| format!("{} ({})", q.id, q.tag))
            .collect();
        report.error(format!(
            "unknown quant {quant_query:?}; available: {}",
            available.join(", ")
        ));
        return report;
    };

    let metadata = match fs::metadata(gguf_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            report.error(format!("{}: {error}", gguf_path.display()));
            return report;
        }
    };
    if !metadata.is_file() {
        report.error(format!("{}: not a regular file", gguf_path.display()));
        return report;
    }
    let actual_bytes = metadata.len();
    if actual_bytes != quant.bytes {
        report.error(format!(
            "{}: {} bytes, but {} expects exactly {} bytes",
            gguf_path.display(),
            actual_bytes,
            quant.id,
            quant.bytes
        ));
    }

    let mut file = match File::open(gguf_path) {
        Ok(file) => file,
        Err(error) => {
            report.error(format!("{}: {error}", gguf_path.display()));
            return report;
        }
    };
    let mut header = [0u8; 8];
    if let Err(error) = file.read_exact(&mut header) {
        report.error(format!(
            "{}: cannot read GGUF header: {error}",
            gguf_path.display()
        ));
        return report;
    }
    if &header[..4] != GGUF_MAGIC {
        report.error(format!(
            "{}: not a GGUF file (first four bytes are {:?})",
            gguf_path.display(),
            &header[..4]
        ));
        return report;
    }
    let gguf_version = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    if gguf_version == 0 {
        report.error(format!(
            "{}: GGUF header has version 0",
            gguf_path.display()
        ));
    }

    if report.errors.is_empty() {
        report.ok(format!(
            "{} matches {} ({}, {} bytes, GGUF v{})",
            gguf_path.display(),
            quant.id,
            quant.file,
            quant.bytes,
            gguf_version
        ));
    }
    report
}

fn sha256_file(path: &Path) -> io::Result<(u64, String)> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        total += read as u64;
    }
    Ok((total, hex(&hasher.finalize())))
}

fn parse_sha256sums(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut sums = BTreeMap::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let mut fields = line.split_whitespace();
        let digest = fields
            .next()
            .ok_or_else(|| format!("line {}: missing digest", index + 1))?;
        let path = fields
            .next()
            .ok_or_else(|| format!("line {}: missing path", index + 1))?;
        if fields.next().is_some() {
            return Err(format!("line {}: unexpected trailing fields", index + 1));
        }
        if !is_sha256_hex(digest) {
            return Err(format!(
                "line {}: digest is not 64 lowercase hex characters",
                index + 1
            ));
        }
        if !is_safe_relative(path) {
            return Err(format!(
                "line {}: path {path:?} is not a safe relative path",
                index + 1
            ));
        }
        if sums.insert(path.to_string(), digest.to_string()).is_some() {
            return Err(format!("line {}: duplicate entry for {path}", index + 1));
        }
    }
    if sums.is_empty() {
        return Err("no entries found".to_string());
    }
    Ok(sums)
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_safe_relative(value: &str) -> bool {
    if value.is_empty() || value.contains('\\') || value.starts_with('/') {
        return false;
    }
    let mut has_component = false;
    for component in Path::new(value).components() {
        match component {
            Component::Normal(_) => has_component = true,
            _ => return false,
        }
    }
    has_component
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vector() {
        let mut hasher = Sha256::new();
        hasher.update(b"abc");
        assert_eq!(
            hex(&hasher.finalize()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_sha256sums() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let text = format!("{digest}  install/install-posix-q3.sh\r\n\n");
        let parsed = parse_sha256sums(&text).expect("valid checksums");
        assert_eq!(parsed.len(), 1);
        assert_eq!(
            parsed.get("install/install-posix-q3.sh"),
            Some(&digest.to_string())
        );
    }

    #[test]
    fn rejects_duplicate_checksum_entries() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let text = format!("{digest}  install/a.sh\n{digest}  install/a.sh\n");
        assert!(parse_sha256sums(&text).is_err());
    }

    #[test]
    fn rejects_unsafe_paths() {
        assert!(is_safe_relative("install/install-posix-q3.sh"));
        assert!(!is_safe_relative("/etc/passwd"));
        assert!(!is_safe_relative("../secret"));
        assert!(!is_safe_relative("install\\install-posix-q3.sh"));
        assert!(!is_safe_relative(""));
    }

    #[test]
    fn rejects_bad_digest_length() {
        let text = "abc  install/a.sh\n";
        assert!(parse_sha256sums(text).is_err());
    }
}
