//! Native launch arguments carry links, never process options or file permissions.
use std::collections::HashSet;
pub const MAX_INCOMING_LINKS: usize = 64;
#[derive(Default)]
pub struct LaunchInbox {
    urls: Vec<String>,
    error: Option<&'static str>,
    sequence: u64,
}
#[derive(serde::Serialize)]
pub struct IncomingBatch {
    pub urls: Vec<String>,
    pub error: Option<&'static str>,
    pub sequence: u64,
}
impl LaunchInbox {
    pub fn offer(&mut self, incoming: Result<Vec<String>, &'static str>) -> bool {
        let urls = match incoming {
            Ok(urls) => urls,
            Err(error) => {
                self.error = Some(error);
                self.sequence += 1;
                return true;
            }
        };
        let mut seen = self.urls.iter().cloned().collect::<HashSet<_>>();
        let mut added = Vec::new();
        for url in urls {
            let Some(url) = crate::input::web_url(&url) else {
                self.error = Some("invalid_url");
                self.sequence += 1;
                return true;
            };
            if seen.insert(url.clone()) {
                added.push(url);
            }
        }
        if self.urls.len() + added.len() > MAX_INCOMING_LINKS {
            self.error = Some("incoming_links_limit");
            self.sequence += 1;
            return true;
        }
        let changed = !added.is_empty();
        self.urls.extend(added);
        if changed {
            self.sequence += 1;
        }
        changed
    }
    pub fn snapshot(&self) -> IncomingBatch {
        IncomingBatch {
            urls: self.urls.clone(),
            error: self.error,
            sequence: self.sequence,
        }
    }
    pub fn acknowledge(&mut self, url: Option<&str>) {
        let before = self.urls.len();
        if let Some(url) = url {
            self.urls.retain(|pending| pending != url);
        }
        if self.error.take().is_some() || self.urls.len() != before {
            self.sequence += 1;
        }
    }
    pub fn take(&mut self) -> IncomingBatch {
        let batch = IncomingBatch {
            urls: std::mem::take(&mut self.urls),
            error: self.error.take(),
            sequence: self.sequence,
        };
        if !batch.urls.is_empty() || batch.error.is_some() {
            self.sequence += 1;
        }
        batch
    }
}
pub fn incoming_links<'a>(
    arguments: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<String>, &'static str> {
    let mut urls = Vec::new();
    let mut seen = HashSet::new();
    let mut skip = false;
    for value in arguments {
        if skip {
            skip = false;
            continue;
        }
        if value == "--data-dir" {
            skip = true;
            continue;
        }
        if value.starts_with('-') {
            continue;
        }
        let value = value.trim();
        let protocol = value
            .get(..9)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("quietdlp:"));
        let web = value
            .get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("http://"))
            || value
                .get(..8)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://"));
        if !protocol && !web {
            continue;
        }
        if value.len() > 8192 {
            return Err("incoming_link_too_long");
        }
        let address = if protocol {
            let parsed = url::Url::parse(value).map_err(|_| "invalid_url")?;
            if !matches!(parsed.host_str(), Some("add" | "download"))
                || !matches!(parsed.path(), "" | "/")
                || parsed.port().is_some()
                || !parsed.username().is_empty()
                || parsed.password().is_some()
                || parsed.fragment().is_some()
            {
                return Err("invalid_url");
            }
            let pairs = parsed.query_pairs().collect::<Vec<_>>();
            if pairs.len() != 1 || pairs[0].0 != "url" {
                return Err("invalid_url");
            }
            pairs[0].1.to_string()
        } else {
            value.to_owned()
        };
        if address.contains('\u{fffd}') {
            return Err("invalid_url");
        }
        let address = crate::input::web_url(&address).ok_or("invalid_url")?;
        if seen.insert(address.clone()) {
            if urls.len() == MAX_INCOMING_LINKS {
                return Err("incoming_links_limit");
            }
            urls.push(address);
        }
    }
    Ok(urls)
}
