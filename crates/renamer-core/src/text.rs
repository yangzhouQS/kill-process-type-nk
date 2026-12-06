/* text.rs — 文本处理工具函数 */

/// 大小写不敏感的全局替换
pub fn replace_ci(hay: &str, find: &str, replace: &str) -> String {
    if find.is_empty() {
        return hay.to_string();
    }
    let lower_hay = hay.to_lowercase();
    let lower_find = find.to_lowercase();
    let mut result = String::with_capacity(hay.len());
    let mut last_end = 0usize;
    let mut search = 0usize;
    while let Some(rel) = lower_hay[search..].find(&lower_find) {
        let abs = search + rel;
        result.push_str(&hay[last_end..abs]);
        result.push_str(replace);
        last_end = abs + find.len();
        search = last_end;
    }
    result.push_str(&hay[last_end..]);
    result
}

/// 标题式大小写
pub fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut upper_next = true;
    for c in s.chars() {
        if c.is_whitespace() || "-_.".contains(c) {
            upper_next = true;
            out.push(c);
        } else if upper_next {
            out.extend(c.to_uppercase());
            upper_next = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// 句子式大小写
pub fn sentence_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut upper_next = true;
    for c in s.chars() {
        if ".!?".contains(c) {
            upper_next = true;
            out.push(c);
        } else if upper_next && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            upper_next = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// 去除括号内容
pub fn strip_bracket_content(s: &str, open: char, close: char) -> String {
    let mut result = String::with_capacity(s.len());
    let mut depth = 0;
    for c in s.chars() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            result.push(c);
        }
    }
    result
}

/// 格式化文件大小
pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}
