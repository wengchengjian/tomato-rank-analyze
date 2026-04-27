use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

use crate::pua::decrypt_pua;
use crate::types::{Chapter, ChapterContent, UA_WEB};

static RE_TRAILING_COMMA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s*([}\]])").unwrap());
static RE_HTML_TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static RE_CHAPTER_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"<div[^>]*class="[^"]*chapter[^"]*"[^>]*>[\s\S]*?<a[^>]*href="/reader/(\d+)"[^>]*>(.*?)</a>[\s\S]*?</div>"#,
    )
    .unwrap()
});

pub fn normalize_cover_url(url: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    if url.starts_with("//") {
        return format!("https:{}", url);
    }
    if url.starts_with("http") {
        return url.to_string();
    }
    format!(
        "https://p3-novel.byteimg.com/{}",
        url.trim_start_matches('/')
    )
}

pub fn parse_initial_state(html: &str) -> Option<serde_json::Value> {
    let marker = "window.__INITIAL_STATE__";
    let pos = html.find(marker)?;
    let rest = &html[pos + marker.len()..];
    let eq_pos = rest.find('=')?;
    let trimmed = rest[eq_pos + 1..].trim();
    if !trimmed.starts_with('{') {
        return None;
    }

    let mut depth = 0u32;
    let mut in_string = false;
    let mut is_escaped = false;
    let mut end = 0;

    for (i, ch) in trimmed.char_indices() {
        if is_escaped {
            is_escaped = false;
            continue;
        }
        if ch == '\\' && in_string {
            is_escaped = true;
            continue;
        }
        if ch == '"' {
            in_string = !in_string;
            continue;
        }
        if !in_string {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
        }
    }

    if depth != 0 || end == 0 {
        return None;
    }

    let raw = &trimmed[..end];
    let raw = raw.replace("undefined", "null");

    let re = RE_TRAILING_COMMA.clone();
    let cleaned = re.replace_all(&raw, "$1").to_string();

    serde_json::from_str(&cleaned).ok()
}

pub async fn http_get(url: &str, ua: &str, cookie: Option<String>) -> Result<String, String> {
    let client = reqwest::Client::new();
    let mut req = client.get(url).header("User-Agent", ua);
    if let Some(c) = cookie {
        let cleaned: String = c.chars().filter(|&ch| ch != '\r' && ch != '\n').collect();
        let cleaned = cleaned.trim();
        if !cleaned.is_empty() {
            req = req.header("Cookie", cleaned);
        }
    }
    let resp = req.send().await.map_err(|e| format!("请求失败: {}", e))?;
    resp.text().await.map_err(|e| format!("读取失败: {}", e))
}

pub async fn http_get_with_retry(
    url: &str,
    ua: &str,
    cookie: Option<String>,
    max_retries: u32,
) -> Result<String, String> {
    let mut attempt = 0;
    let mut backoff = 0.6;
    loop {
        attempt += 1;
        match http_get(url, ua, cookie.clone()).await {
            Ok(body) => return Ok(body),
            Err(e) => {
                if attempt >= max_retries {
                    return Err(format!("重试{}次后失败: {}", max_retries, e));
                }
                let sleep_ms = ((backoff + rand::random::<f64>() * 0.3).min(3.0) * 1000.0) as u64;
                tokio::time::sleep(std::time::Duration::from_millis(sleep_ms)).await;
                backoff = (backoff * 2.0).min(3.0);
            }
        }
    }
}

fn clean_html_content(raw: &str) -> String {
    raw.replace("<p>", "\n")
        .replace("</p>", "")
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .trim()
        .to_string()
}

fn strip_html_tags(s: &str) -> String {
    RE_HTML_TAGS.replace_all(s, "").to_string()
}

pub async fn fetch_chapter_content_inner(
    chapter_id: &str,
    cookie: Option<String>,
) -> Result<ChapterContent, String> {
    let html = http_get(
        &format!("https://fanqienovel.com/reader/{}", chapter_id),
        UA_WEB,
        cookie,
    )
    .await?;

    let state = parse_initial_state(&html).ok_or("无法解析页面状态")?;

    let title = state["reader"]["chapterData"]["title"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let raw_content = state["reader"]["chapterData"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let plain = strip_html_tags(&clean_html_content(&raw_content));
    let content = decrypt_pua(&plain);
    Ok(ChapterContent { title, content })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BookPageDetail {
    pub(crate) synopsis: String,
    pub(crate) chapters: Vec<Chapter>,
}

fn extract_synopsis_from_page_state(state: &serde_json::Value) -> String {
    let paths = [
        &["bookInfo", "description"],
        &["bookDetail", "description"],
        &["bookData", "description"],
        &["bookInfo", "abstract"],
        &["bookDetail", "abstract"],
    ];
    for path in &paths {
        let mut cur = state;
        let mut found = true;
        for key in *path {
            cur = match cur.get(*key) {
                Some(v) => v,
                None => {
                    found = false;
                    break;
                }
            };
        }
        if found {
            if let Some(s) = cur.as_str() {
                let decrypted = decrypt_pua(s);
                if !decrypted.is_empty() {
                    return decrypted;
                }
            }
        }
    }
    String::new()
}

fn extract_chapters_from_page(html: &str) -> Vec<Chapter> {
    let re = RE_CHAPTER_BLOCK.clone();

    let mut chapters = Vec::new();
    for cap in re.captures_iter(html) {
        if let (Some(id), Some(title)) = (cap.get(1), cap.get(2)) {
            let raw_title = strip_html_tags(title.as_str());
            let title = decrypt_pua(&raw_title);
            chapters.push(Chapter {
                id: id.as_str().to_string(),
                index: (chapters.len() + 1) as i32,
                title,
                is_free: true,
            });
        }
    }
    chapters
}

pub async fn fetch_book_page_detail(book_id: &str) -> Result<BookPageDetail, String> {
    let html = http_get_with_retry(
        &format!("https://fanqienovel.com/page/{}", book_id),
        UA_WEB,
        None,
        3,
    )
    .await?;

    let state = parse_initial_state(&html);

    let synopsis = state
        .as_ref()
        .map(|s| extract_synopsis_from_page_state(s))
        .filter(|s| !s.is_empty())
        .unwrap_or_default();

    let chapters = extract_chapters_from_page(&html);

    Ok(BookPageDetail { synopsis, chapters })
}
