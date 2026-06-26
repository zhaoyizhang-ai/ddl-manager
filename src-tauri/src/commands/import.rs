use serde::{Deserialize, Serialize};
use reqwest::Client;
use regex::Regex;
use scraper::{Html, Selector};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH, Duration};
use tauri::State;
use crate::db::Database;
use crate::commands::project::normalize_project_name;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportDdl {
    pub course_name: String,
    pub title: String,
    pub deadline: Option<String>,
    pub kind: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub success: bool,
    pub message: String,
    pub items: Vec<ImportDdl>,
}

// Cookie 存储
#[derive(Debug, Clone)]
struct CookieJar {
    cookies: HashMap<String, String>,
}

impl CookieJar {
    fn new() -> Self {
        Self { cookies: HashMap::new() }
    }

    fn set_cookies_from_response(&mut self, headers: &reqwest::header::HeaderMap) {
        for value in headers.get_all("set-cookie").iter() {
            if let Ok(s) = value.to_str() {
                if let Some(part) = s.split(';').next() {
                    let mut parts = part.splitn(2, '=');
                    if let (Some(name), Some(value)) = (parts.next(), parts.next()) {
                        self.cookies.insert(name.trim().to_string(), value.trim().to_string());
                    }
                }
            }
        }
    }

    fn to_string(&self) -> String {
        self.cookies.iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

fn get_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .to_string()
}

fn chrono_to_iso_string() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // 简单转换为 ISO 格式 (UTC+8 近似)
    let days = now / 86400;
    let secs = now % 86400;
    let hours = secs / 3600 + 8; // UTC+8
    let minutes = (secs % 3600) / 60;
    // 简化: 直接返回 "YYYY-MM-DDTHH:MM:SS" 格式用于字符串比较
    // 用更简单的方法: 返回当前时间的 ISO 字符串
    let mut y = 1970;
    let mut remaining_days = days;
    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if remaining_days < days_in_year { break; }
        remaining_days -= days_in_year;
        y += 1;
    }
    let leap = is_leap(y);
    let month_days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut m = 0;
    while m < 12 && remaining_days >= month_days[m] {
        remaining_days -= month_days[m];
        m += 1;
    }
    let d = remaining_days + 1;
    let h = hours % 24;
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:00", y, m + 1, d, h, minutes)
}

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

async fn fetch_with_redirect(
    client: &Client,
    url: &str,
    cookie: &CookieJar,
    method: &str,
    body: Option<String>,
) -> Result<(String, CookieJar), String> {
    let mut current_url = url.to_string();
    let mut jar = cookie.clone();
    let mut redirect_count = 0;

    loop {
        let mut req = if method == "POST" {
            client.post(&current_url)
        } else {
            client.get(&current_url)
        };

        req = req.header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36");
        let cookie_str = jar.to_string();
        if !cookie_str.is_empty() {
            req = req.header("Cookie", &cookie_str);
        }

        if let Some(ref b) = body {
            req = req.header("Content-Type", "application/x-www-form-urlencoded");
            req = req.body(b.clone());
        }

        let res = req.send().await.map_err(|e| format!("请求失败: {}", e))?;

        jar.set_cookies_from_response(res.headers());

        let status = res.status().as_u16();
        let is_redirect = status >= 300 && status < 400;

        if is_redirect && redirect_count < 10 {
            if let Some(location) = res.headers().get("location") {
                let loc = location.to_str().unwrap_or("");
                current_url = if loc.starts_with("http") {
                    loc.to_string()
                } else {
                    format!("https://course.pku.edu.cn{}", loc)
                };
                redirect_count += 1;
                continue;
            }
        }

        let text = res.text().await.map_err(|e| format!("读取响应失败: {}", e))?;
        return Ok((text, jar));
    }
}

// ============================================================
//  解析函数 — 完全复刻 pkuddl 的 cheerio 逻辑
//  使用 scraper (Rust 版 cheerio) + CSS 选择器
// ============================================================

// 辅助：从 ElementRef 收集所有后代文本 (等价于 cheerio .text())
macro_rules! collect_text {
    ($node:expr) => {
        $node.descendants()
            .filter_map(|n| n.value().as_text())
            .map(|t| t.text.as_ref())
            .collect::<Vec<_>>()
            .join("")
    };
}

// 完全复刻 pkuddl 的 getCourses 逻辑
// pkuddl: $('div.portlet').each → isCurrent + $('ul.courseListing li a')
// 返回 (key, name, is_current)
fn parse_courses(html: &str) -> Vec<(String, String, bool)> {
    let document = Html::parse_document(html);
    let re = Regex::new(r"key=([\d_]+),").unwrap();
    let mut courses = Vec::new();

    let portlet_sel = Selector::parse("div.portlet").unwrap();
    let title_sel = Selector::parse("span.moduleTitle").unwrap();
    let link_sel = Selector::parse("ul.courseListing li a").unwrap();

    for portlet in document.select(&portlet_sel) {
        let title_text = portlet.select(&title_sel)
            .next()
            .map(|t| t.text().collect::<String>())
            .unwrap_or_default();
        let is_current = title_text.contains("当前") || title_text.contains("Current");

        for a in portlet.select(&link_sel) {
            let href = a.value().attr("href").unwrap_or("");
            if let Some(caps) = re.captures(href) {
                let key = caps[1].to_string();
                let raw_name = a.text().collect::<String>();
                let name = normalize_course_name(&raw_name);
                if !name.is_empty() {
                    eprintln!("[import]   课程: {} (key={}, current={})", name, key, is_current);
                    courses.push((key, name, is_current));
                }
            }
        }
    }

    courses
}

fn normalize_course_name(raw_name: &str) -> String {
    let collapsed = raw_name.split_whitespace().collect::<Vec<_>>().join(" ");
    let patterns = [
        r"^[\*wW]+\s*[:：]\s*",
        r"^\d{4}[-—–]\d{4}\s*(?:学年)?\s*(?:第?[一二三四上下春秋冬夏0-9]+学期)?\s*[:：\-—–]?\s*",
        r"^\d{4}\s*(?:春|夏|秋|冬|Spring|Summer|Autumn|Fall|Winter)\s*[:：\-—–]?\s*",
        r"^\[[^\]]*(?:学年|学期|春|夏|秋|冬|Spring|Summer|Autumn|Fall|Winter)[^\]]*\]\s*",
    ];

    let mut name = collapsed;
    for pattern in patterns {
        if let Ok(re) = Regex::new(pattern) {
            name = re.replace(&name, "").to_string();
        }
    }

    normalize_project_name(&name)
}

// 完全复刻 pkuddl 的 getCourseMenu 逻辑
// pkuddl: $('#courseMenuPalette_contents > li > a').each
fn parse_course_menu(html: &str) -> HashMap<String, String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("#courseMenuPalette_contents > li > a").unwrap();
    let mut entries = HashMap::new();

    for a in document.select(&selector) {
        let text = a.text().collect::<String>().trim().to_string();
        let href = a.value().attr("href").unwrap_or("").to_string();
        if !text.is_empty() && !href.is_empty() {
            entries.insert(text, href);
        }
    }

    entries
}

// 完全复刻 pkuddl 的 getAllContents 中提取 content_id 的逻辑
fn get_content_ids_from_menu(menu: &HashMap<String, String>) -> Vec<String> {
    let re = Regex::new(r"content_id=([^&]+)").unwrap();
    let mut content_ids = Vec::new();
    for (_text, href) in menu {
        if href.contains("listContent.jsp") {
            if let Some(caps) = re.captures(href) {
                content_ids.push(caps[1].to_string());
            }
        }
    }
    content_ids
}

// 完全复刻 pkuddl 的 getCourseContents 逻辑
// pkuddl: $('#content_listContainer > li').each →
//   $li.find('img').first().attr('alt')
//   $li.children().eq(1) → titleDiv (注意: .children() 只返回元素节点)
//   titleDiv.attr('id'), titleDiv.text().trim(), titleDiv.find('a').length > 0
#[derive(Debug, Clone)]
struct ContentItem {
    id: String,
    title: String,
    kind: String,
    has_link: bool,
}

fn parse_course_contents(html: &str) -> Vec<ContentItem> {
    let document = Html::parse_document(html);
    let li_sel = Selector::parse("#content_listContainer > li").unwrap();
    let img_sel = Selector::parse("img").unwrap();

    let mut items = Vec::new();

    for li in document.select(&li_sel) {
        // pkuddl: $li.find('img').first().attr('alt')
        let kind = li.select(&img_sel)
            .next()
            .and_then(|img| img.value().attr("alt"))
            .map(|alt| match alt {
                "作业" => "assignment",
                "测试" => "quiz",
                "内容文件夹" => "folder",
                "文件" => "file",
                "项目" => "document",
                _ => "unknown",
            })
            .unwrap_or("unknown");

        // pkuddl: $li.children().eq(1) — jQuery .children() 只返回元素节点，不包括文本节点
        // scraper 的 .children() 包含所有节点（含文本节点），所以需要过滤
        let element_children: Vec<_> = li.children()
            .filter(|child| child.value().is_element())
            .collect();

        if element_children.len() < 2 {
            eprintln!("[import]   li 元素子节点不足2个，跳过 (只有 {} 个)", element_children.len());
            continue;
        }
        let title_div = &element_children[1];

        let id = title_div.value().as_element()
            .and_then(|e| e.attr("id"))
            .unwrap_or("")
            .to_string();

        if id.is_empty() {
            eprintln!("[import]   title_div 没有 id，跳过");
            continue;
        }

        // pkuddl: titleDiv.text().trim()
        let title = collect_text!(title_div).trim().to_string();

        // pkuddl: titleDiv.find('a').length > 0
        let has_link = title_div.descendants()
            .any(|n| n.value().as_element().map(|e| e.name() == "a").unwrap_or(false));

        eprintln!("[import]   内容项: kind={}, id={}, title={}, has_link={}", kind, id, title, has_link);

        if !title.is_empty() {
            items.push(ContentItem {
                id,
                title,
                kind: kind.to_string(),
                has_link,
            });
        }
    }

    items
}

// 完全复刻 pkuddl 的 getAssignmentDeadline 逻辑
// pkuddl: $('#assignMeta2 + div').text() — assignMeta2 的下一个兄弟 div
fn parse_deadline_from_assignment(html: &str) -> Option<String> {
    let document = Html::parse_document(html);

    // 方式1：尝试用 CSS 选择器 #assignMeta2 + div
    let deadline_text = Selector::parse("#assignMeta2 + div")
        .ok()
        .and_then(|sel| document.select(&sel).next())
        .map(|el| el.text().collect::<String>())
        .unwrap_or_default();

    let text = if deadline_text.trim().is_empty() {
        // 方式2：回退到全页面搜索日期
        collect_text!(document.root_element())
    } else {
        deadline_text
    };

    // pkuddl: parseDeadline — 匹配 "2024年12月25日 星期三 下午11:59"
    parse_chinese_date(&text)
}

// 完全复刻 pkuddl 的 getQuizDeadline 逻辑
fn parse_deadline_from_quiz(html: &str) -> Option<String> {
    let document = Html::parse_document(html);
    let body_text = collect_text!(document.root_element());

    // pkuddl: bodyText.match(/(\d{4}年\d{1,2}月\d{1,2}日\s*星期.\s*(?:上午|下午)\d{1,2}:\d{1,2})/)
    parse_chinese_date(&body_text)
}

fn parse_chinese_date(text: &str) -> Option<String> {
    let date_re = Regex::new(r"(\d{4})年(\d{1,2})月(\d{1,2})日\s*星期.\s*(上午|下午)(\d{1,2}):(\d{1,2})").unwrap();
    date_re.captures(text).and_then(|caps| {
        let year = caps[1].parse::<i32>().ok()?;
        let month = caps[2].parse::<u32>().ok()?;
        let day = caps[3].parse::<u32>().ok()?;
        let mut hour = caps[5].parse::<u32>().ok()?;
        let minute = caps[6].parse::<u32>().ok()?;

        if &caps[4] == "下午" && hour < 12 {
            hour += 12;
        }
        if &caps[4] == "上午" && hour == 12 {
            hour = 0;
        }

        Some(format!("{:04}-{:02}-{:02}T{:02}:{:02}:00", year, month, day, hour, minute))
    })
}

#[tauri::command]
pub async fn import_from_pku(
    db: State<'_, Database>,
    username: String,
    password: String,
    otp: String,
    current_semester_only: bool,
    future_only: bool,
) -> Result<ImportResult, String> {
    let client = Client::builder()
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    let empty_jar = CookieJar::new();

    // Step 1: IAAA 登录 (完全复刻 pkuddl)
    eprintln!("[import] Step 1: IAAA 登录...");
    let check_url = format!(
        "https://iaaa.pku.edu.cn/iaaa/isMobileAuthen.do?appId=blackboard&userName={}&_rand={}",
        username, get_timestamp()
    );
    let (check_text, jar1) = fetch_with_redirect(&client, &check_url, &empty_jar, "GET", None).await?;
    eprintln!("[import] OTP check: {}", check_text);

    let login_body = format!(
        "appid=blackboard&userName={}&password={}&randCode=&smsCode=&otpCode={}&redirUrl=http://course.pku.edu.cn/webapps/bb-sso-BBLEARN/execute/authValidate/campusLogin",
        username, password, otp
    );
    let (login_text, _) = fetch_with_redirect(&client, "https://iaaa.pku.edu.cn/iaaa/oauthlogin.do", &jar1, "POST", Some(login_body)).await?;
    eprintln!("[import] IAAA response: {}", login_text);

    let login_data: serde_json::Value = serde_json::from_str(&login_text)
        .map_err(|e| format!("解析登录响应失败: {}", e))?;

    if !login_data["success"].as_bool().unwrap_or(false) {
        let msg = login_data["errors"]["msg"].as_str().unwrap_or("登录失败");
        return Err(msg.to_string());
    }

    let token = login_data["token"].as_str().ok_or("获取 token 失败")?;
    eprintln!("[import] 登录成功, got token");

    // Step 2: SSO 登录 (完全复刻 pkuddl — 新建 jar，跟随重定向)
    eprintln!("[import] Step 2: SSO 登录...");
    let sso_url = format!(
        "https://course.pku.edu.cn/webapps/bb-sso-BBLEARN/execute/authValidate/campusLogin?_rand={}&token={}",
        get_timestamp(), token
    );
    let (_, jar) = fetch_with_redirect(&client, &sso_url, &empty_jar, "GET", None).await?;
    eprintln!("[import] SSO 登录完成, cookies: {}", jar.cookies.len());

    // Step 3: 获取课程列表 (完全复刻 pkuddl 的 getCourses)
    eprintln!("[import] Step 3: 获取课程列表...");
    let (courses_html, _) = fetch_with_redirect(&client, "https://course.pku.edu.cn/webapps/portal/execute/tabs/tabAction?tab_tab_group_id=_1_1", &jar, "GET", None).await?;
    eprintln!("[import] 课程页面长度: {} bytes", courses_html.len());
    let all_courses = parse_courses(&courses_html);
    eprintln!("[import] 找到 {} 门课程", all_courses.len());

    // 按学期筛选
    let courses: Vec<_> = if current_semester_only {
        all_courses.into_iter().filter(|(_, _, is_current)| *is_current).collect()
    } else {
        all_courses
    };
    eprintln!("[import] 筛选后 {} 门课程 (current_semester_only={})", courses.len(), current_semester_only);

    if courses.is_empty() {
        eprintln!("[import] 警告: 没有找到任何课程！HTML 前 500 字符: {}", &courses_html[..500.min(courses_html.len())]);
    }

    let mut all_items = Vec::new();

    // Step 4: 遍历课程 (完全复刻 pkuddl 的 getAllDDL)
    for (course_id, course_name, _is_current) in &courses {
        eprintln!("[import] === 处理课程: {} (id={}) ===", course_name, course_id);

        // 获取课程菜单 (完全复刻 pkuddl 的 getCourseMenu)
        let menu_url = format!(
            "https://course.pku.edu.cn/webapps/blackboard/execute/announcement?method=search&context=course_entry&course_id={}&handle=announcements_entry&mode=view",
            course_id
        );

        let menu_html = match fetch_with_redirect(&client, &menu_url, &jar, "GET", None).await {
            Ok((html, _)) => html,
            Err(e) => {
                eprintln!("[import] 获取菜单失败 {}: {}", course_name, e);
                continue;
            }
        };

        let menu = parse_course_menu(&menu_html);
        eprintln!("[import] 菜单项: {} 个", menu.len());
        for (text, href) in &menu {
            let display_href = if href.len() > 60 { format!("{}...", &href[..60]) } else { href.clone() };
            eprintln!("[import]   菜单: {} -> {}", text, display_href);
        }

        let content_ids = get_content_ids_from_menu(&menu);
        eprintln!("[import] 内容ID: {} 个 {:?}", content_ids.len(), content_ids);

        if content_ids.is_empty() {
            eprintln!("[import] 警告: 没有找到内容ID！菜单 HTML 前 500 字符: {}", &menu_html[..500.min(menu_html.len())]);
        }

        // getAllContents: 递归遍历内容 (完全复刻 pkuddl 的 probe 逻辑)
        let mut all_contents: Vec<ContentItem> = Vec::new();
        let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut probe = content_ids;

        while !probe.is_empty() {
            let batch: Vec<String> = probe.drain(..8.min(probe.len())).collect();
            for content_id in batch {
                let list_url = format!(
                    "https://course.pku.edu.cn/webapps/blackboard/content/listContent.jsp?content_id={}&course_id={}",
                    content_id, course_id
                );

                match fetch_with_redirect(&client, &list_url, &jar, "GET", None).await {
                    Ok((html, _)) => {
                        let items = parse_course_contents(&html);
                        eprintln!("[import] 内容 {} 解析到 {} 项", content_id, items.len());

                        for item in items {
                            if visited.contains(&item.id) {
                                continue;
                            }
                            visited.insert(item.id.clone());
                            all_contents.push(item.clone());

                            // 如果有链接 (folder)，加入 probe 继续遍历
                            if item.has_link {
                                probe.push(item.id);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("[import] 获取内容失败 {}: {}", content_id, e);
                    }
                }
            }
        }

        let assignment_count = all_contents.iter().filter(|c| c.kind == "assignment").count();
        let quiz_count = all_contents.iter().filter(|c| c.kind == "quiz").count();
        eprintln!("[import] 课程 {} 总内容: {} 项, assignments: {}, quizzes: {}", course_name, all_contents.len(), assignment_count, quiz_count);

        // 过滤出 assignment 和 quiz 类型 (完全复刻 pkuddl)
        let items: Vec<ContentItem> = all_contents.into_iter()
            .filter(|c| c.kind == "assignment" || c.kind == "quiz")
            .collect();

        for a in items {
            // 获取截止时间 (完全复刻 pkuddl)
            let deadline = if a.kind == "quiz" {
                let quiz_url = format!(
                    "https://course.pku.edu.cn/webapps/assessment/take/launchAssessment?content_id={}&course_id={}&mode=view",
                    a.id, course_id
                );
                match fetch_with_redirect(&client, &quiz_url, &jar, "GET", None).await {
                    Ok((html, _)) => parse_deadline_from_quiz(&html),
                    Err(_) => None,
                }
            } else {
                let assignment_url = format!(
                    "https://course.pku.edu.cn/webapps/assignment/uploadAssignment?action=newAttempt&content_id={}&course_id={}",
                    a.id, course_id
                );
                match fetch_with_redirect(&client, &assignment_url, &jar, "GET", None).await {
                    Ok((html, _)) => parse_deadline_from_assignment(&html),
                    Err(_) => None,
                }
            };

            eprintln!("[import]   {}: deadline={:?}", a.title, deadline);
            all_items.push(ImportDdl {
                course_name: course_name.clone(),
                title: a.title,
                deadline,
                kind: a.kind,
            });
        }
    }

    eprintln!("[import] === 完成: 总共提取 {} 个任务 ===", all_items.len());

    // Step 5: 保存到数据库
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    // 获取当前时间用于 future_only 过滤
    let now = chrono_to_iso_string();

    let importable_items: Vec<&ImportDdl> = all_items
        .iter()
        .filter(|item| {
            if let Some(deadline) = item.deadline.as_ref() {
                !future_only || deadline > &now
            } else {
                false
            }
        })
        .collect();

    // 只为真正有可导入 DDL 的课程自动创建/查找对应的项目
    let mut course_names: Vec<String> = importable_items
        .iter()
        .map(|item| item.course_name.clone())
        .collect();
    course_names.sort();
    course_names.dedup();
    let mut course_project_map: HashMap<String, i64> = HashMap::new();

    for name in &course_names {
        // 查找已有同名项目
        let existing: Option<i64> = conn.query_row(
            "SELECT id FROM projects WHERE name = ?1",
            rusqlite::params![name],
            |row| row.get(0),
        ).ok();

        let project_id = if let Some(id) = existing {
            eprintln!("[import] 项目已存在: {} (id={})", name, id);
            id
        } else {
            // 自动创建项目，使用随机颜色
            let colors = ["#6366f1", "#8b5cf6", "#ec4899", "#f43f5e", "#f59e0b", "#10b981", "#06b6d4", "#3b82f6"];
            let color_idx = name.len() % colors.len();
            conn.execute(
                "INSERT INTO projects (name, color) VALUES (?1, ?2)",
                rusqlite::params![name, colors[color_idx]],
            ).ok();
            let new_id = conn.last_insert_rowid();
            eprintln!("[import] 自动创建项目: {} (id={}, color={})", name, new_id, colors[color_idx]);
            new_id
        };
        course_project_map.insert(name.clone(), project_id);
    }

    // 清理本次扫描到、但没有任何 DDL 的空课程项目。
    for (_, name, _) in &courses {
        if course_names.contains(name) {
            continue;
        }
        let delete_count = conn.execute(
            "DELETE FROM projects
             WHERE name = ?1
               AND NOT EXISTS (
                 SELECT 1 FROM ddl_items WHERE ddl_items.project_id = projects.id
               )",
            rusqlite::params![name],
        ).unwrap_or(0);
        if delete_count > 0 {
            eprintln!("[import] 清理空课程项目: {}", name);
        }
    }

    eprintln!("[import] 课程项目映射: {:?}", course_project_map);

    let mut imported = 0;

    for item in &importable_items {
        let Some(ref deadline) = item.deadline else {
            continue;
        };
        let Some(pid) = course_project_map.get(&item.course_name).copied() else {
            continue;
        };

        conn.execute(
            "INSERT INTO ddl_items (project_id, title, description, ddl_time, priority, status)
             SELECT ?1, ?2, NULL, ?3, ?4, ?5
             WHERE NOT EXISTS (
                SELECT 1 FROM ddl_items
                WHERE project_id = ?1 AND title = ?2 AND ddl_time = ?3
             )",
            rusqlite::params![
                pid,
                item.title,
                deadline,
                1,
                0
            ],
        ).ok();
        if conn.changes() > 0 {
            imported += 1;
        }
    }

    Ok(ImportResult {
        success: true,
        message: format!("成功导入 {} 个任务", imported),
        items: importable_items.into_iter().cloned().collect(),
    })
}

#[tauri::command]
pub fn clear_all_data(db: State<'_, Database>) -> Result<String, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM ddl_items", []).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM projects", []).map_err(|e| e.to_string())?;
    Ok("已清除所有数据".to_string())
}
