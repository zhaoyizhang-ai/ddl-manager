use serde::{Deserialize, Serialize};
use reqwest::Client;
use regex::Regex;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;
use crate::db::Database;

#[derive(Debug, Serialize, Deserialize)]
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

fn get_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .to_string()
}

fn parse_courses_from_html(html: &str) -> Vec<(String, String)> {
    let re = Regex::new(r#"href="[^"]*key=([\d_]+),[^"]*"[^>]*>([^<]+)</a>"#).unwrap();
    let mut courses = Vec::new();

    for caps in re.captures_iter(html) {
        let key = caps[1].to_string();
        let name = caps[2].to_string()
            .split(':')
            .last()
            .unwrap_or(&caps[2])
            .trim()
            .to_string();
        if !name.is_empty() {
            courses.push((key, name));
        }
    }

    courses
}

fn parse_content_ids(html: &str) -> Vec<String> {
    let re = Regex::new(r"content_id=([^&]+)").unwrap();
    re.captures_iter(html)
        .map(|caps| caps[1].to_string())
        .collect()
}

fn parse_deadline_from_html(html: &str) -> Option<String> {
    // Try to find deadline text
    let re = Regex::new(r#"id="assignMeta2"[^>]*>.*?</div>\s*<div[^>]*>([^<]+)</div>"#).unwrap();
    let deadline_text = re.captures(html).map(|c| c[1].to_string()).unwrap_or_default();

    if deadline_text.is_empty() {
        // Try alternative pattern
        let alt_re = Regex::new(r"(\d{4})年(\d{1,2})月(\d{1,2})日\s*星期.\s*(上午|下午)(\d{1,2}):(\d{1,2})").unwrap();
        if let Some(caps) = alt_re.captures(html) {
            return parse_deadline_parts(&caps);
        }
        return None;
    }

    let date_re = Regex::new(r"(\d{4})年(\d{1,2})月(\d{1,2})日\s*星期.\s*(上午|下午)(\d{1,2}):(\d{1,2})").unwrap();
    date_re.captures(&deadline_text).and_then(|caps| parse_deadline_parts(&caps))
}

fn parse_deadline_parts(caps: &regex::Captures) -> Option<String> {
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
}

fn parse_title_from_html(html: &str) -> String {
    let re = Regex::new(r#"<h1[^>]*>([^<]+)</h1>"#).unwrap();
    re.captures(html)
        .map(|c| c[1].trim().to_string())
        .unwrap_or_else(|| "未知作业".to_string())
}

async fn fetch_url(client: &Client, url: &str) -> Result<String, String> {
    let res = client.get(url)
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    res.text().await.map_err(|e| format!("读取响应失败: {}", e))
}

#[tauri::command]
pub async fn import_from_pku(
    db: State<'_, Database>,
    username: String,
    password: String,
    otp: String,
    project_id: i64,
) -> Result<ImportResult, String> {
    let client = Client::builder()
        .danger_accept_invalid_certs(true)
        .cookie_store(true)
        .build()
        .map_err(|e| format!("创建客户端失败: {}", e))?;

    // Step 1: Check OTP
    let check_url = format!(
        "https://iaaa.pku.edu.cn/iaaa/isMobileAuthen.do?appId=blackboard&userName={}&_rand={}",
        username, get_timestamp()
    );

    fetch_url(&client, &check_url).await?;

    // Step 2: OAuth login
    let login_url = "https://iaaa.pku.edu.cn/iaaa/oauthlogin.do";
    let mut params = HashMap::new();
    params.insert("appid", "blackboard");
    params.insert("userName", username.as_str());
    params.insert("password", password.as_str());
    params.insert("randCode", "");
    params.insert("smsCode", "");
    params.insert("otpCode", otp.as_str());
    params.insert("redirUrl", "http://course.pku.edu.cn/webapps/bb-sso-BBLEARN/execute/authValidate/campusLogin");

    let login_res = client.post(login_url)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("登录请求失败: {}", e))?;

    let login_data: serde_json::Value = login_res.json().await
        .map_err(|e| format!("解析登录响应失败: {}", e))?;

    if !login_data["success"].as_bool().unwrap_or(false) {
        let msg = login_data["errors"]["msg"].as_str().unwrap_or("登录失败");
        return Err(msg.to_string());
    }

    let token = login_data["token"].as_str().ok_or("获取 token 失败")?;

    // Step 3: SSO login
    let sso_url = format!(
        "https://course.pku.edu.cn/webapps/bb-sso-BBLEARN/execute/authValidate/campusLogin?_rand={}&token={}",
        get_timestamp(), token
    );

    fetch_url(&client, &sso_url).await?;

    // Step 4: Get courses
    let courses_url = "https://course.pku.edu.cn/webapps/portal/execute/tabs/tabAction?tab_tab_group_id=_1_1";
    let courses_html = fetch_url(&client, courses_url).await?;
    let courses = parse_courses_from_html(&courses_html);

    let mut all_items = Vec::new();

    // Step 5: Get assignments for each course
    for (course_id, course_name) in courses {
        let menu_url = format!(
            "https://course.pku.edu.cn/webapps/blackboard/execute/announcement?method=search&context=course_entry&course_id={}&handle=announcements_entry&mode=view",
            course_id
        );

        let menu_html = match fetch_url(&client, &menu_url).await {
            Ok(html) => html,
            Err(_) => continue,
        };

        let content_ids = parse_content_ids(&menu_html);

        for content_id in content_ids {
            let assignment_url = format!(
                "https://course.pku.edu.cn/webapps/assignment/uploadAssignment?action=newAttempt&content_id={}&course_id={}",
                content_id, course_id
            );

            if let Ok(html) = fetch_url(&client, &assignment_url).await {
                let title = parse_title_from_html(&html);
                let deadline = parse_deadline_from_html(&html);

                if deadline.is_some() {
                    all_items.push(ImportDdl {
                        course_name: course_name.clone(),
                        title,
                        deadline,
                        kind: "assignment".to_string(),
                    });
                }
            }
        }
    }

    // Step 6: Save to database
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut imported = 0;

    for item in &all_items {
        if let Some(ref deadline) = item.deadline {
            conn.execute(
                "INSERT INTO ddl_items (project_id, title, description, ddl_time, priority, status) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    project_id,
                    format!("[{}] {}", item.course_name, item.title),
                    format!("从教学网导入 ({})", item.kind),
                    deadline,
                    1,
                    0
                ],
            ).ok();
            imported += 1;
        }
    }

    Ok(ImportResult {
        success: true,
        message: format!("成功导入 {} 个任务", imported),
        items: all_items,
    })
}
