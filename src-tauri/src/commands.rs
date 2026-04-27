use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::Semaphore;

use crate::a_bogus::generate_a_bogus;
use crate::api::{
    fetch_book_page_detail, fetch_chapter_content_inner, http_get, http_get_with_retry,
    normalize_cover_url,
};
use crate::pua::decrypt_pua;
use crate::types::{
    Book, Chapter, ChapterContent, DownloadProgress, ExportProgress, LeaderboardGroup,
    LeaderboardItem, UA_RANK, UA_WEB,
};

/// 获取排行榜分组列表
#[tauri::command]
async fn fetch_leaderboards() -> Result<Vec<LeaderboardGroup>, String> {
    let html = http_get("https://fanqienovel.com/rank", UA_WEB, None).await?;

    let Ok(re) =
        Regex::new(r#"class="arco-menu-inner"([\s\S]*?)</div>\s*</div>\s*</div>\s*</div>"#)
    else {
        return fallback_groups();
    };
    let Some(caps) = re.captures(&html) else {
        return fallback_groups();
    };
    let Some(menu_match) = caps.get(1) else {
        return fallback_groups();
    };

    let menu_html = menu_match.as_str();
    let blocks: Vec<&str> = menu_html
        .split(r#"class="arco-menu-inline-header""#)
        .collect();

    let mut groups: Vec<LeaderboardGroup> = Vec::new();
    for (i, block) in blocks.iter().enumerate().skip(1) {
        let title = Regex::new(r"<span><span>([^<]+)</span></span>")
            .ok()
            .and_then(|re| re.captures(block))
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| format!("分组 {}", i));

        let mut items: Vec<LeaderboardItem> = Vec::new();
        if let Ok(link_re) = Regex::new(r#"<a[^>]*href="/rank/([^"]+)"[^>]*>([^<]+)</a>"#) {
            for cap in link_re.captures_iter(block) {
                items.push(LeaderboardItem {
                    id: cap.get(1).unwrap().as_str().to_string(),
                    name: cap.get(2).unwrap().as_str().to_string(),
                });
            }
        }

        if !items.is_empty() {
            groups.push(LeaderboardGroup { title, items });
        }
    }

    if groups.is_empty() {
        return fallback_groups();
    }
    Ok(groups)
}

/// 排行榜解析失败时的兜底数据
fn fallback_groups() -> Result<Vec<LeaderboardGroup>, String> {
    Ok(vec![
        LeaderboardGroup {
            title: "男频阅读榜".to_string(),
            items: vec![LeaderboardItem {
                id: "1_2_1141".to_string(),
                name: "西方奇幻".to_string(),
            }],
        },
        LeaderboardGroup {
            title: "女频阅读榜".to_string(),
            items: vec![LeaderboardItem {
                id: "0_2_1139".to_string(),
                name: "古风世情".to_string(),
            }],
        },
    ])
}

/// 根据排行榜 ID 获取书籍列表
#[tauri::command]
async fn fetch_books(leaderboard_id: String) -> Result<Vec<Book>, String> {
    let parts: Vec<&str> = leaderboard_id.split('_').collect();
    let gender = parts.first().unwrap_or(&"1");
    let category_id = if parts.len() > 2 { parts[2] } else { "1141" };
    let rank_mold = if parts.len() > 1 { parts[1] } else { "1" };

    let query = format!(
        "app_id=2503&rank_list_type=3&offset=0&limit=30&category_id={}&rank_version=&gender={}&rankMold={}",
        category_id, gender, rank_mold
    );
    let a_bogus = generate_a_bogus(&query, UA_RANK);
    let api_url = format!(
        "https://fanqienovel.com/api/rank/category/list?{}&a_bogus={}",
        query, a_bogus
    );

    let body = http_get(&api_url, UA_RANK, None).await?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON解析失败: {}", e))?;

    let rank_list = json["data"]["book_list"]
        .as_array()
        .cloned()
        .unwrap_or_default();

    let mut books: Vec<Book> = Vec::new();
    for (idx, item) in rank_list.iter().enumerate() {
        let sf = |keys: &[&str]| -> String {
            keys.iter()
                .find_map(|&k| item.get(k).and_then(|v| v.as_str()).map(|s| s.to_string()))
                .unwrap_or_default()
        };

        books.push(Book {
            id: sf(&["book_id", "bookId"]),
            rank: (idx + 1) as i32,
            title: decrypt_pua(&sf(&["bookName", "book_name"])),
            author: decrypt_pua(&sf(&["author", "author_name"])),
            synopsis: decrypt_pua(&sf(&["abstract", "description"])),
            cover: normalize_cover_url(&sf(&[
                "thumbUri",
                "thumb_url",
                "thumbUrl",
                "cover",
                "cover_url",
                "img_url",
            ])),
            summary: None,
        });
    }

    if books.is_empty() {
        books.push(Book {
            id: "1".to_string(),
            rank: 1,
            title: "获取失败".to_string(),
            author: "System".to_string(),
            synopsis: "Api rate limit / Blocked".to_string(),
            cover: String::new(),
            summary: None,
        });
    }

    Ok(books)
}

/// 获取书籍章节列表
#[tauri::command]
async fn fetch_chapters(book_id: String, cookie: Option<String>) -> Result<Vec<Chapter>, String> {
    let body = http_get_with_retry(
        &format!(
            "https://fanqienovel.com/api/reader/directory/detail?bookId={}",
            book_id
        ),
        UA_WEB,
        cookie.clone(),
        3,
    )
    .await?;

    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON解析失败: {}", e))?;
    let data = &json["data"];

    let items = data
        .get("chapterListWithVolume")
        .or_else(|| data.get("list"))
        .or_else(|| data.get("item_list"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let flat: Vec<serde_json::Value> = if !items.is_empty() && items[0].is_array() {
        items
            .iter()
            .filter_map(|v| v.as_array())
            .flatten()
            .cloned()
            .collect()
    } else {
        items
    };

    let mut chapters: Vec<Chapter> = Vec::new();
    for c in &flat {
        let safe = |k1: &str, k2: &str| -> String {
            c.get(k1)
                .or_else(|| c.get(k2))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };

        let need_pay = c
            .get("needPay")
            .or_else(|| c.get("need_pay"))
            .and_then(|v| v.as_i64())
            .unwrap_or(1);
        let is_paid_story = c
            .get("isPaidStory")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        chapters.push(Chapter {
            id: safe("itemId", "item_id"),
            index: (chapters.len() + 1) as i32,
            title: decrypt_pua(&safe("title", "chapterName")),
            is_free: need_pay == 0 && !is_paid_story,
        });
    }

    Ok(chapters)
}

/// 读取单章内容
#[tauri::command]
async fn read_chapter(
    chapter_id: String,
    cookie: Option<String>,
) -> Result<ChapterContent, String> {
    fetch_chapter_content_inner(&chapter_id, cookie.clone()).await
}

/// 并发下载整本书并保存为文本文件
#[tauri::command]
async fn download_book(
    app: tauri::AppHandle,
    task_id: String,
    _book_title: String,
    chapter_ids: Vec<String>,
    chapter_titles: HashMap<String, String>,
    cookie: Option<String>,
    save_path: String,
) -> Result<(), String> {
    let total = chapter_ids.len();
    if total == 0 {
        return Err("没有可下载的章节".to_string());
    }

    let completed = Arc::new(AtomicUsize::new(0));
    let semaphore = Arc::new(Semaphore::new(5));
    let results: Arc<tokio::sync::Mutex<Vec<(usize, String, String)>>> =
        Arc::new(tokio::sync::Mutex::new(Vec::with_capacity(total)));

    let mut join_set = tokio::task::JoinSet::new();

    for (idx, cid) in chapter_ids.into_iter().enumerate() {
        let sem = semaphore.clone();
        let comp = completed.clone();
        let res = results.clone();
        let app_h = app.clone();
        let tid = task_id.clone();
        let cookie_val = cookie.clone();
        let title = chapter_titles.get(&cid).cloned().unwrap_or_default();
        let total_n = total;

        join_set.spawn(async move {
            let _permit = sem.acquire().await.unwrap();

            let text = match fetch_chapter_content_inner(&cid, cookie_val.clone()).await {
                Ok(ch) => ch.content,
                Err(_) => "[获取失败]".to_string(),
            };

            tokio::time::sleep(std::time::Duration::from_millis(300)).await;

            res.lock().await.push((idx, title.clone(), text));

            let c = comp.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = app_h.emit(
                "download-progress",
                DownloadProgress {
                    task_id: tid,
                    completed: c,
                    total: total_n,
                },
            );
        });
    }

    while let Some(res) = join_set.join_next().await {
        if let Err(e) = res {
            return Err(format!("下载任务失败: {}", e));
        }
    }

    let mut results = Arc::try_unwrap(results)
        .map_err(|_| "内部错误".to_string())?
        .into_inner();
    results.sort_by_key(|(idx, _, _)| *idx);

    let mut full_content = String::new();
    for (_, title, text) in &results {
        full_content.push_str(&format!("\n\n=== {} ===\n\n{}\n", title, text));
    }

    tokio::fs::write(&save_path, full_content.as_bytes())
        .await
        .map_err(|e| format!("保存文件失败: {}", e))?;

    Ok(())
}

/// CSV 字段转义：双引号替换为两个双引号
fn csv_escape(s: &str) -> String {
    s.replace('"', "\"\"")
}

/// AI 分析结果（chapters_text 和 original_index 仅用于内部映射，不参与序列化）
#[derive(Debug, Serialize, Deserialize)]
struct BookSummaryOutput {
    title: String,
    summary: String,
    #[serde(skip)]
    original_index: usize,
}

/// 解析 AI 返回的 JSON，兼容数组格式和对象包裹格式
fn parse_ai_json(content: &str) -> Option<Vec<BookSummaryOutput>> {
    let trimmed = content.trim();
    if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).ok()
    } else {
        let wrapped = format!("{{\"data\":{}}}", trimmed);
        serde_json::from_str::<serde_json::Value>(&wrapped)
            .ok()
            .and_then(|v| serde_json::from_value(v["data"].clone()).ok())
    }
}

const DEFAULT_SYSTEM_PROMPT: &str = r#"你是一位资深网文编辑，擅长从小说的开篇章节、金手指设计和核心卖点进行结构化分析。现在需要对批量提供的小说进行总结。

【输出格式】
- 只输出一个合法的 JSON 数组，不要输出任何其他文字、注释或解释。
- 数组中的每个元素是一个对象，必须包含且仅包含四个 key："title", "author", "synopsis", "summary"。
- 保持输入提供的小说顺序和数量，不得增减。
- "title"：小说标题（字符串）。
- "summary"：对该小说的开篇套路总结，总字数控制在 500~800 字。必须分为以下四个自然段落（不用 Markdown 标题，直接分段）：
  第一段：核心卖点
  第二段：金手指设计
  第三段：开篇章节拆解
  第四段：整体节奏与钩子

【summary 各段内容要求】
1. 核心卖点：小说最独特的看点、目标读者类型、核心情绪爽点（如"废柴逆袭""苟道发育""无敌碾压"等）。
2. 金手指设计：包含「来源」「核心功能」「限制」「成长阶梯」四项。每一项都必须基于原文。如果原文未明确某一条，请写"原文未提及"，严禁添加"推测""可能"等词。
3. 开篇章节拆解：
   - 如果你收到了正文章节，在此段第一句写"【基于正文】"，然后严格按照提供的章节逐章分析。如果提供的章节数 ≤ 5，逐章描述每章的核心作用（代入感建立、结尾钩子、金手指登场/进展）。如果章节数 > 5，允许按情节阶段合并总结（例如"第1-3章：……；第4-6章：……"），但必须点明关键转折。
   - 如果你没有收到正文章节，在此段第一句写"【无正文】"，然后根据简介和常见套路合理概括，但不得逐章列出具体章号，只能用 2-4 句话概述典型开篇模式。
4. 整体节奏与钩子：概括开篇部分的情绪起伏、钩子的递进关系。至少给出 2 个具体的、非套路的长期悬念（例如"某角色的真实身份""某件宝物的最终作用"），避免使用"后续如何变强"这类万能话术。

【额外约束】
- 严禁编造未提供的章节号或内容。
- 避免在"核心卖点"和"整体节奏与钩子"中使用相同或高度相似的措辞。
- 每一段末尾请使用句号结束。
- JSON 中的所有字符串使用双引号，内部双引号转义为 \"，换行符转义为 \n。"#;

const DEFAULT_USER_PROMPT_TEMPLATE: &str = r#"请分析以下批量小说，按照 system prompt 的要求输出 JSON 数组。
以下提供{book_count}部小说的元数据及前{chapters}章正文片段：
---
{book_descriptions}"#;

/// 批量生成书籍摘要：先并发收集详情，再分批调用 AI
async fn generate_summaries_internal(
    api_key: &str,
    api_base_url: &str,
    api_model: &str,
    books: &[Book],
    chapters_to_analyze: usize,
    app: &tauri::AppHandle,
    cookie: &str,
    system_prompt: Option<&str>,
    user_prompt_template: Option<&str>,
) -> Result<Vec<BookSummaryOutput>, String> {
    let total = books.len();
    let completed = Arc::new(AtomicUsize::new(0));
    let semaphore = Arc::new(Semaphore::new(3));
    let descriptions: Arc<tokio::sync::Mutex<Vec<(usize, String, String)>>> =
        Arc::new(tokio::sync::Mutex::new(Vec::with_capacity(total)));

    // ── 阶段一：并发收集书籍详情与正文 ──
    let mut join_set = tokio::task::JoinSet::new();

    for (idx, book) in books.iter().enumerate() {
        let sem = semaphore.clone();
        let comp = completed.clone();
        let desc = descriptions.clone();
        let app_h = app.clone();
        let book_id = book.id.clone();
        let book_title = book.title.clone();
        let book_author = book.author.clone();
        let book_synopsis = book.synopsis.clone();
        let total_n = total;
        let ch_count = chapters_to_analyze;
        let cookie = cookie.to_string();
        join_set.spawn(async move {
            let _permit = sem.acquire().await.unwrap();

            let page_detail = fetch_book_page_detail(&book_id).await.ok();
            let full_synopsis = page_detail
                .as_ref()
                .map(|p| p.synopsis.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or(book_synopsis);

            let mut chapters_text = String::new();
            if let Some(detail) = &page_detail {
                for ch in detail.chapters.iter().take(ch_count) {
                    if let Ok(content) =
                        fetch_chapter_content_inner(&ch.id, Some(cookie.clone())).await
                    {
                        chapters_text
                            .push_str(&format!("\n【{}】\n{}\n", content.title, content.content));
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                }
            }
            if chapters_text.is_empty() {
                eprintln!("（无可用的免费章节内容）: {}", book_title);
                chapters_text = "（无可用的免费章节内容）".to_string();
            }

            let entry = format!(
                r#"作品{}：
标题：{}
作者：{}
简介：{}
前{}章正文片段：
{}"#,
                idx + 1,
                book_title,
                book_author,
                full_synopsis,
                ch_count,
                chapters_text
            );

            desc.lock().await.push((idx, entry, chapters_text));

            let c = comp.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = app_h.emit(
                "export-progress",
                ExportProgress {
                    completed: c,
                    total: total_n,
                    message: format!("已收集 {}/{} 本小说详情", c, total_n),
                },
            );
        });
    }

    while let Some(res) = join_set.join_next().await {
        if let Err(e) = res {
            eprintln!("收集书籍详情失败: {}", e);
        }
    }

    let mut descriptions = Arc::try_unwrap(descriptions)
        .map_err(|_| "内部错误".to_string())?
        .into_inner();
    descriptions.sort_by_key(|(idx, _, _)| *idx);
    let chapters_texts: Vec<String> = descriptions.iter().map(|(_, _, c)| c.clone()).collect();
    let book_descriptions: Vec<String> = descriptions.into_iter().map(|(_, d, _)| d).collect();

    eprintln!(
        "[export] 书籍详情收集完毕，共 {} 本，分批发送 AI 分析...",
        book_descriptions.len()
    );

    // ── 阶段二：分批调用 AI 分析 ──
    let effective_system_prompt = system_prompt.unwrap_or(DEFAULT_SYSTEM_PROMPT);
    let effective_user_template = user_prompt_template.unwrap_or(DEFAULT_USER_PROMPT_TEMPLATE);
    let api_url = format!("{}/chat/completions", api_base_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;

    let batch_size = 3;
    let total_batches = (book_descriptions.len() + batch_size - 1) / batch_size;
    let mut all_results: Vec<BookSummaryOutput> = Vec::with_capacity(book_descriptions.len());

    for (batch_idx, chunk) in book_descriptions.chunks(batch_size).enumerate() {
        let batch_num = batch_idx + 1;
        let global_offset = batch_idx * batch_size;

        eprintln!(
            "[export] AI 批次 {}/{}，包含 {} 本小说",
            batch_num,
            total_batches,
            chunk.len()
        );

        let _ = app.emit(
            "export-progress",
            ExportProgress {
                completed: batch_idx,
                total: total_batches,
                message: format!(
                    "AI 分析中 ({}/{})，正在处理第 {}-{} 本...",
                    batch_num,
                    total_batches,
                    global_offset + 1,
                    global_offset + chunk.len()
                ),
            },
        );

        let batch_prompt = effective_user_template
            .replace("{book_count}", &chunk.len().to_string())
            .replace("{chapters}", &chapters_to_analyze.to_string())
            .replace("{book_descriptions}", &chunk.join("\n---\n"));

        let request_body = serde_json::json!({
            "model": api_model,
            "messages": [
                { "role": "system", "content": effective_system_prompt },
                { "role": "user", "content": batch_prompt }
            ],
            "temperature": 0.3,
            "response_format": {"type": "json_object"}
        });

        let response = client
            .post(&api_url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await
            .map_err(|e| format!("AI请求失败 (批次{}): {}", batch_num, e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            eprintln!("[export] AI 批次 {} 错误 ({}): {}", batch_num, status, body);
            continue;
        }

        let resp_json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("解析AI响应失败 (批次{}): {}", batch_num, e))?;

        let content = resp_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("");

        let Some(parsed) = parse_ai_json(content) else {
            eprintln!("[export] AI 批次 {} 解析失败", batch_num);
            continue;
        };

        for (i, mut output) in parsed.into_iter().enumerate() {
            output.original_index = global_offset + i;
            all_results.push(output);
        }
    }

    Ok(all_results)
}

/// 导出书籍数据为 CSV 文件（含 AI 套路总结）
#[tauri::command]
async fn export_csv(
    app: tauri::AppHandle,
    books: Vec<Book>,
    _leaderboard_id: String,
    save_path: String,
    top_n: usize,
    chapters_to_analyze: usize,
    cookie: String,
    system_prompt: Option<String>,
    user_prompt_template: Option<String>,
) -> Result<(), String> {
    let effective_top = top_n.min(books.len());
    let emit_progress = |completed: usize, total: usize, message: &str| {
        let _ = app.emit(
            "export-progress",
            ExportProgress {
                completed,
                total,
                message: message.to_string(),
            },
        );
    };

    emit_progress(0, effective_top, "准备导出...");

    let mut summaries: HashMap<usize, String> = HashMap::new();

    let api_key = env::var("OPENAI_API_KEY")
        .or_else(|_| env::var("DEEPSEEK_API_KEY"))
        .unwrap_or_default();
    let api_base_url =
        env::var("OPENAI_BASE_URL").unwrap_or_else(|_| "https://api.deepseek.com".to_string());
    let api_model = env::var("OPENAI_MODEL").unwrap_or_else(|_| "deepseek-chat".to_string());

    if !api_key.is_empty() && effective_top > 0 {
        let top_books: Vec<Book> = books.iter().take(effective_top).cloned().collect();
        let n = top_books.len();
        emit_progress(
            0,
            n,
            &format!("正在分析{}本小说的前{}章内容...", n, chapters_to_analyze),
        );

        match generate_summaries_internal(
            &api_key,
            &api_base_url,
            &api_model,
            &top_books,
            chapters_to_analyze,
            &app,
            &cookie,
            system_prompt.as_deref(),
            user_prompt_template.as_deref(),
        )
        .await
        {
            Ok(summs) => {
                for s in &summs {
                    summaries.insert(s.original_index, s.summary.clone());
                }
            }
            Err(e) => eprintln!("AI摘要失败: {}", e),
        }
    }

    emit_progress(effective_top, effective_top, "正在写入CSV文件...");

    let mut csv = String::from("\u{FEFF}序号,书名,作者,简介,套路总结\n");
    for (idx, b) in books[..effective_top].iter().enumerate() {
        let summary = summaries
            .get(&idx)
            .map(|s| csv_escape(s))
            .unwrap_or_default();

        csv.push_str(&format!(
            "{},\"{}\",\"{}\",\"{}\",\"{}\"\n",
            b.rank,
            csv_escape(&b.title),
            csv_escape(&b.author),
            csv_escape(&b.synopsis),
            summary
        ));
    }

    tokio::fs::write(&save_path, csv.as_bytes())
        .await
        .map_err(|e| format!("保存失败: {}", e))?;

    emit_progress(effective_top, effective_top, "导出完成!");

    Ok(())
}

/// 检测是否配置了 AI API Key
#[tauri::command]
async fn check_deepseek_key() -> Result<bool, String> {
    let api_key = env::var("OPENAI_API_KEY")
        .or_else(|_| env::var("DEEPSEEK_API_KEY"))
        .unwrap_or_default();
    Ok(!api_key.is_empty())
}

/// 用系统默认程序打开文件
#[tauri::command]
async fn open_file(path: String) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &path])
        .spawn()
        .map_err(|e| format!("打开文件失败: {}", e))?;
    Ok(())
}

/// 应用入口：加载 .env 环境变量并启动 Tauri
pub fn run_app() {
    if let Ok(path) = std::env::current_exe() {
        if let Some(dir) = path.parent() {
            let _ = dotenv::from_path(&dir.join(".env"));
        }
    }
    let _ = dotenv::dotenv();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            fetch_leaderboards,
            fetch_books,
            fetch_chapters,
            read_chapter,
            download_book,
            export_csv,
            check_deepseek_key,
            open_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
