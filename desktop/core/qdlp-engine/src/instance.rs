use sha2::{Digest, Sha256};
use std::{io, path::Path};
/// A test data override always receives a separate native IPC/mutex namespace.
pub fn fixture_identifier(production: &str, data: &Path) -> io::Result<String> {
    if production.is_empty()
        || production.len() > 100
        || !production
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    {
        return Err(io::Error::other("invalid application identifier"));
    }
    let canonical = data.canonicalize()?;
    if !canonical.is_dir() {
        return Err(io::Error::other("invalid isolated data directory"));
    }
    let mut digest = Sha256::new();
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        for unit in canonical.as_os_str().encode_wide() {
            digest.update(unit.to_le_bytes());
        }
    }
    #[cfg(not(windows))]
    digest.update(canonical.as_os_str().as_encoded_bytes());
    Ok(format!("{production}.fixture.{:x}", digest.finalize()))
}
