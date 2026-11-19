use std::io;

#[cfg(windows)]
pub fn protect(value: &[u8]) -> io::Result<Vec<u8>> {
    transform(value, true)
}
#[cfg(windows)]
pub fn unprotect(value: &[u8]) -> io::Result<Vec<u8>> {
    transform(value, false)
}

#[cfg(windows)]
fn transform(value: &[u8], encrypt: bool) -> io::Result<Vec<u8>> {
    use windows::{
        Win32::{
            Foundation::{HLOCAL, LocalFree},
            Security::Cryptography::*,
        },
        core::PCWSTR,
    };
    if value.len() > 1_000_000 {
        return Err(io::Error::other("secret input too large"));
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: value.len() as u32,
        pbData: value.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if encrypt {
            CryptProtectData(
                &input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
        .map_err(io::Error::other)?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as _)));
        Ok(bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cookie {
    pub domain: String,
    pub subdomains: bool,
    pub path: String,
    pub secure: bool,
    pub expires: i64,
    pub name: String,
    pub value: String,
}
pub(crate) fn validate_cookie(cookie: &Cookie) -> io::Result<()> {
    if cookie.domain.is_empty()
        || cookie.domain.len() > 253
        || cookie.domain.chars().any(char::is_control)
        || qdlp_core::input::host_of(&format!("https://{}", cookie.domain)).as_deref()
            != Some(cookie.domain.as_str())
        || !cookie.path.starts_with('/')
        || cookie.path.chars().any(char::is_control)
        || cookie.name.is_empty()
        || cookie.name.chars().any(char::is_control)
        || cookie.value.chars().any(char::is_control)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid cookie row",
        ));
    }
    Ok(())
}
fn cookie_domain_allowed(domain: &str) -> bool {
    // Reject single labels and known public suffixes. This small guard is not
    // a complete public suffix list: https://publicsuffix.org/list/
    domain.contains('.')
        && domain.split('.').all(|label| !label.is_empty())
        && !matches!(domain, "co.uk" | "com.au" | "co.jp" | "com.br")
}
pub fn parse_cookies(text: &str) -> io::Result<Vec<Cookie>> {
    if text.len() > 1_000_000 {
        return Err(io::Error::other("cookie file too large"));
    }
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 7
            || fields[0].is_empty()
            || !fields[2].starts_with('/')
            || fields[5].is_empty()
            || !matches!(fields[1], "TRUE" | "FALSE")
            || !matches!(fields[3], "TRUE" | "FALSE")
        {
            return Err(io::Error::other("invalid cookie row"));
        }
        let domain = fields[0].trim_start_matches('.').to_ascii_lowercase();
        if domain.contains(['/', ':', ' ', '\\']) || domain.is_empty() {
            return Err(io::Error::other("invalid cookie domain"));
        }
        let cookie = Cookie {
            domain,
            subdomains: fields[1] == "TRUE",
            path: fields[2].into(),
            secure: fields[3] == "TRUE",
            expires: fields[4].parse().map_err(io::Error::other)?,
            name: fields[5].into(),
            value: fields[6].into(),
        };
        validate_cookie(&cookie)?;
        if !cookie_domain_allowed(&cookie.domain) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid cookie domain",
            ));
        }
        out.push(cookie);
    }
    Ok(out)
}
pub fn cookies_for<'a>(
    cookies: &'a [Cookie],
    host: &str,
    https: bool,
    request_path: &str,
    now: i64,
) -> Vec<&'a Cookie> {
    let host = host.to_ascii_lowercase();
    cookies
        .iter()
        .filter(|cookie| {
            let scope = host == cookie.domain
                || (cookie.subdomains && host.ends_with(&format!(".{}", cookie.domain)));
            let suffix = request_path.strip_prefix(&cookie.path);
            let path = suffix.is_some_and(|suffix| {
                suffix.is_empty() || cookie.path.ends_with('/') || suffix.starts_with('/')
            });
            // Older encrypted jars are still readable, but wide domains cannot be sent.
            cookie_domain_allowed(&cookie.domain)
                && scope
                && path
                && (!cookie.secure || https)
                && (cookie.expires == 0 || cookie.expires > now)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_cookies_keep_their_original_domain_and_path() {
        let cookies=parse_cookies(".example.test\tTRUE\t/private\tTRUE\t0\tmarker\tsynthetic\nother.test\tFALSE\t/\tFALSE\t0\tmarker\tother").unwrap();
        assert_eq!(
            cookies_for(&cookies, "sub.example.test", true, "/private/page", 10).len(),
            1
        );
        assert!(cookies_for(&cookies, "evilexample.test", true, "/private/page", 10).is_empty());
        assert!(cookies_for(&cookies, "example.test", true, "/privately", 10).is_empty());
        assert!(cookies_for(&cookies, "example.test", false, "/private/page", 10).is_empty());
        assert_eq!(
            cookies_for(&cookies, "other.test", true, "/", 10)[0].value,
            "other"
        );
    }
    #[cfg(windows)]
    #[test]
    fn dpapi_round_trip_and_tampering_use_only_synthetic_bytes() {
        let secret = b"synthetic-test-value";
        let mut encrypted = protect(secret).unwrap();
        assert!(
            !encrypted
                .windows(secret.len())
                .any(|window| window == secret)
        );
        assert_eq!(unprotect(&encrypted).unwrap(), secret);
        let last = encrypted.len() - 1;
        encrypted[last] ^= 1;
        assert!(unprotect(&encrypted).is_err());
    }
}
