use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NoteStyle {
    #[default]
    Plain,
    Bold,
    Italic,
    BoldItalic,
    Code,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteSpan {
    pub text: String,
    #[serde(default)]
    pub style: NoteStyle,
    #[serde(default)]
    pub url: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum NoteBlock {
    Heading {
        level: usize,
        spans: Vec<NoteSpan>,
    },
    Paragraph {
        spans: Vec<NoteSpan>,
    },
    Item {
        marker: String,
        depth: usize,
        spans: Vec<NoteSpan>,
    },
    Code {
        text: String,
    },
    Rule,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotesError {
    TooLarge,
}
fn plain(text: impl Into<String>) -> NoteSpan {
    NoteSpan {
        text: text.into(),
        style: NoteStyle::Plain,
        url: None,
    }
}
fn merge(spans: Vec<NoteSpan>) -> Vec<NoteSpan> {
    let mut out: Vec<NoteSpan> = Vec::new();
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        if let Some(last) = out.last_mut()
            && last.style == span.style
            && last.url == span.url
        {
            last.text.push_str(&span.text);
        } else {
            out.push(span);
        }
    }
    out
}
fn style(bold: bool, italic: bool) -> NoteStyle {
    match (bold, italic) {
        (true, true) => NoteStyle::BoldItalic,
        (true, false) => NoteStyle::Bold,
        (false, true) => NoteStyle::Italic,
        _ => NoteStyle::Plain,
    }
}
fn flush_text(
    buffer: &mut String,
    out: &mut Vec<NoteSpan>,
    bold: bool,
    italic: bool,
    url: Option<&str>,
) {
    if !buffer.is_empty() {
        out.push(NoteSpan {
            text: std::mem::take(buffer),
            style: style(bold, italic),
            url: url.map(str::to_owned),
        });
    }
}
fn safe_target(text: &str) -> Option<&str> {
    crate::input::web_url(text).map(|_| text)
}
fn find_close(text: &str, marker: &str, from: usize, c: char) -> Option<usize> {
    let mut search = from;
    while let Some(relative) = text[search..].find(marker) {
        let at = search + relative;
        let before = text[..at].chars().next_back()?;
        let next = text[at + marker.len()..].chars().next();
        if !before.is_whitespace()
            && before != c
            && next != Some(c)
            && (c == '*' || !next.is_some_and(char::is_alphanumeric))
        {
            return Some(at);
        }
        search = at + c.len_utf8();
    }
    None
}
fn inline_part(
    text: &str,
    bold: bool,
    italic: bool,
    url: Option<&str>,
    depth: usize,
) -> Vec<NoteSpan> {
    static IMAGE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^!\[([^\[\]]*)\]\([^)]*\)").unwrap());
    static LINK: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^\[([^\[\]]*)\]\(\s*((?:[^()\s]|\([^()\s]*\))*)(?:\s+"[^"]*")?\s*\)"#)
            .unwrap()
    });
    static AUTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^<(https?://[^<>\s]+)>").unwrap());
    if depth > 32 {
        return vec![plain(text.replace(['*', '`'], "").replace("~~", ""))];
    }
    let mut out = Vec::new();
    let mut buffer = String::new();
    let mut i = 0;
    while i < text.len() {
        let tail = &text[i..];
        let c = tail.chars().next().unwrap();
        if c == '\\'
            && let Some(next) = tail[1..].chars().next()
            && "\\`*_{}[]()#+-.!|~<>&".contains(next)
        {
            buffer.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        if c == '`' {
            let run = tail.bytes().take_while(|c| *c == b'`').count();
            let marker = "`".repeat(run);
            if let Some(end) = text[i + run..].find(&marker) {
                flush_text(&mut buffer, &mut out, bold, italic, url);
                out.push(NoteSpan {
                    text: text[i + run..i + run + end].trim().into(),
                    style: NoteStyle::Code,
                    url: url.map(str::to_owned),
                });
                i += run + end + run;
            } else {
                i += run;
            }
            continue;
        }
        if c == '!'
            && let Some(m) = IMAGE.captures(tail)
        {
            buffer.push_str(&m[1]);
            i += m[0].len();
            continue;
        }
        if c == '['
            && let Some(m) = LINK.captures(tail)
        {
            flush_text(&mut buffer, &mut out, bold, italic, url);
            let target = safe_target(&m[2]).or(url);
            let label = if m[1].trim().is_empty() { &m[2] } else { &m[1] };
            out.extend(inline_part(label, bold, italic, target, depth + 1));
            i += m[0].len();
            continue;
        }
        if c == '<'
            && let Some(m) = AUTO.captures(tail)
        {
            flush_text(&mut buffer, &mut out, bold, italic, url);
            out.push(NoteSpan {
                text: m[1].into(),
                style: style(bold, italic),
                url: safe_target(&m[1]).map(str::to_owned),
            });
            i += m[0].len();
            continue;
        }
        if c == '*' || c == '_' {
            let run = tail.chars().take_while(|ch| *ch == c).count();
            let size = run.min(3);
            let marker = c.to_string().repeat(size);
            let after = i + size;
            let opens = text[after..]
                .chars()
                .next()
                .is_some_and(|ch| !ch.is_whitespace())
                && (c == '*'
                    || i == 0
                    || !text[..i].chars().next_back().unwrap().is_alphanumeric());
            if let Some(end) = if opens {
                find_close(text, &marker, after, c)
            } else {
                None
            } {
                flush_text(&mut buffer, &mut out, bold, italic, url);
                out.extend(inline_part(
                    &text[after..end],
                    bold || size >= 2,
                    italic || size != 2,
                    url,
                    depth + 1,
                ));
                i = end + size;
            } else {
                if c == '_' {
                    buffer.push_str(&marker);
                }
                i += run;
            }
            continue;
        }
        if tail.starts_with("~~") {
            if let Some(end) = text[i + 2..].find("~~").filter(|end| *end > 0) {
                flush_text(&mut buffer, &mut out, bold, italic, url);
                out.extend(inline_part(
                    &text[i + 2..i + 2 + end],
                    bold,
                    italic,
                    url,
                    depth + 1,
                ));
                i += 2 + end + 2;
            } else {
                i += 2;
            }
            continue;
        }
        buffer.push(c);
        i += c.len_utf8();
    }
    flush_text(&mut buffer, &mut out, bold, italic, url);
    merge(out)
}
fn inline(text: &str) -> Vec<NoteSpan> {
    inline_part(text, false, false, None, 0)
}
fn strip_html(text: &str) -> String {
    static HTML: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?[a-z!][^>]*>").unwrap());
    HTML.replace_all(text, |c: &regex::Captures<'_>| {
        let tag = c[0].to_ascii_lowercase();
        if tag.starts_with("<https://") || tag.starts_with("<http://") {
            c[0].to_owned()
        } else if tag.starts_with("<br") {
            " ".into()
        } else {
            String::new()
        }
    })
    .replace("&nbsp;", " ")
    .replace("&lt;", "<")
    .replace("&gt;", ">")
    .replace("&quot;", "\"")
    .replace("&amp;", "&")
}
fn flush_paragraph(paragraph: &mut String, blocks: &mut Vec<NoteBlock>) {
    if !paragraph.trim().is_empty() {
        blocks.push(NoteBlock::Paragraph {
            spans: inline(paragraph.trim()),
        });
    }
    paragraph.clear();
}
fn rule(text: &str) -> bool {
    let chars: Vec<_> = text.chars().filter(|c| !c.is_whitespace()).collect();
    chars.len() >= 3 && matches!(chars[0], '-' | '*' | '_') && chars.iter().all(|c| *c == chars[0])
}
pub fn parse_notes(markdown: &str) -> Result<Vec<NoteBlock>, NotesError> {
    if markdown.len() > 200000 {
        return Err(NotesError::TooLarge);
    }
    static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
    static HEADING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*?)\s*#*$").unwrap());
    static ITEM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$").unwrap());
    static TASK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([ xX])\]\s+(.*)$").unwrap());
    static TABLE_RULE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^:?-+:?$").unwrap());
    static LONG_HASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{7,}\s*").unwrap());
    let text = markdown.replace("\r\n", "\n").replace('\r', "\n");
    let text = COMMENT.replace_all(&text, "");
    let mut blocks = Vec::new();
    let mut paragraph = String::new();
    let mut code = String::new();
    let mut fence: Option<&str> = None;
    let mut indents: Vec<usize> = Vec::new();
    for raw in text.split('\n') {
        if let Some(open) = fence {
            if raw.trim().starts_with(open) {
                flush_paragraph(&mut paragraph, &mut blocks);
                blocks.push(NoteBlock::Code {
                    text: code.trim_end_matches('\n').into(),
                });
                code.clear();
                fence = None;
                indents.clear();
            } else {
                code.push_str(raw);
                code.push('\n');
            }
            continue;
        }
        let stripped = strip_html(raw);
        let line = stripped.trim_end();
        let mut body = line.trim();
        while let Some(rest) = body.strip_prefix('>') {
            body = rest.trim_start();
        }
        if body.starts_with("```") || body.starts_with("~~~") {
            flush_paragraph(&mut paragraph, &mut blocks);
            fence = Some(if body.starts_with('`') { "```" } else { "~~~" });
            continue;
        }
        if body.is_empty() {
            flush_paragraph(&mut paragraph, &mut blocks);
            continue;
        }
        if rule(body) {
            flush_paragraph(&mut paragraph, &mut blocks);
            blocks.push(NoteBlock::Rule);
            indents.clear();
            continue;
        }
        if let Some(m) = HEADING.captures(body) {
            flush_paragraph(&mut paragraph, &mut blocks);
            blocks.push(NoteBlock::Heading {
                level: m[1].len().min(3),
                spans: inline(&m[2]),
            });
            indents.clear();
            continue;
        }
        if body.starts_with('|') {
            let cells: Vec<_> = body.trim_matches('|').split('|').map(str::trim).collect();
            flush_paragraph(&mut paragraph, &mut blocks);
            if !cells.iter().all(|c| TABLE_RULE.is_match(c)) {
                blocks.push(NoteBlock::Paragraph {
                    spans: inline(
                        &cells
                            .iter()
                            .copied()
                            .filter(|c| !c.is_empty())
                            .collect::<Vec<_>>()
                            .join(" · "),
                    ),
                });
                indents.clear();
            }
            continue;
        }
        if line.trim() == body
            && let Some(m) = ITEM.captures(line)
        {
            let width = m[1].replace('\t', "    ").len();
            while indents.last().is_some_and(|n| *n > width) {
                indents.pop();
            }
            if indents.last().is_none_or(|n| *n < width) {
                indents.push(width);
            }
            let marker = if m[2].starts_with(|c: char| c.is_ascii_digit()) {
                format!("{}.", &m[2][..m[2].len() - 1])
            } else {
                "•".into()
            };
            let mut spans = Vec::new();
            let item = &m[3];
            if let Some(task) = TASK.captures(item) {
                spans.push(plain(if task[1].trim().is_empty() {
                    "☐ "
                } else {
                    "☑ "
                }));
                spans.extend(inline(&task[2]));
            } else {
                spans = inline(item);
            }
            flush_paragraph(&mut paragraph, &mut blocks);
            blocks.push(NoteBlock::Item {
                marker,
                depth: indents.len() - 1,
                spans: merge(spans),
            });
            continue;
        }
        if line.starts_with("  ")
            && paragraph.is_empty()
            && let Some(NoteBlock::Item { spans, .. }) = blocks.last_mut()
        {
            let mut joined = std::mem::take(spans);
            joined.push(plain(" "));
            joined.extend(inline(body));
            *spans = merge(joined);
            continue;
        }
        if body.chars().all(|c| c == '#') {
            flush_paragraph(&mut paragraph, &mut blocks);
            continue;
        }
        paragraph.push_str(&LONG_HASH.replace(body, ""));
        paragraph.push(' ');
        if blocks.len() > 10000 {
            return Err(NotesError::TooLarge);
        }
    }
    flush_paragraph(&mut paragraph, &mut blocks);
    if fence.is_some() {
        blocks.push(NoteBlock::Code {
            text: code.trim_end_matches('\n').into(),
        });
    }
    Ok(blocks)
}
