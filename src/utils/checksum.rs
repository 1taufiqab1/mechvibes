use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::io::Read;
use std::path::Path;

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        let _ = write!(out, "{:02x}", byte);
    }

    out
}

pub(crate) fn verify_file_sha256(path: &Path, expected: &str) -> Result<(), String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Cannot open {}: {}", path.display(), e))?;

    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];

    loop {
        let read = file
            .read(&mut buf)
            .map_err(|e| format!("Cannot read {}: {}", path.display(), e))?;

        if read == 0 {
            break;
        }

        hasher.update(&buf[..read]);
    }

    let actual = hex_encode(&hasher.finalize());
    let expected_lower = expected.trim().to_lowercase();

    if actual == expected_lower {
        Ok(())
    } else {
        Err(format!(
            "Checksum mismatch: expected {}, got {}",
            expected_lower, actual
        ))
    }
}
