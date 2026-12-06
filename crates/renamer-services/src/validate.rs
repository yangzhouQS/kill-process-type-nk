/* validate.rs — 新名称校验（5 类问题 + Windows 路径边界） */

use renamer_core::model::{Diagnostic, DiagnosticKind, Severity};

/// Windows 保留名称
const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL",
    "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Windows 禁止字符
const INVALID_CHARS: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// 校验结果
pub struct ValidationResult {
    pub diagnostics: Vec<Diagnostic>,
    pub has_blocking: bool,
}

impl ValidationResult {
    pub fn ok() -> Self {
        Self { diagnostics: Vec::new(), has_blocking: false }
    }
    pub fn add(&mut self, severity: Severity, kind: DiagnosticKind, id: Option<u64>, msg: String) {
        self.diagnostics.push(Diagnostic { id, severity, kind, message: msg });
        if severity == Severity::Error { self.has_blocking = true; }
    }
}

/// 校验单个名称
pub fn validate_name(name: &str, id: Option<u64>) -> ValidationResult {
    let mut result = ValidationResult::ok();
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);

    // 1. 保留名
    let stem_upper = stem.to_uppercase();
    let stem_no_ext = stem_upper.split('.').next().unwrap_or("");
    if RESERVED_NAMES.contains(&stem_no_ext) {
        result.add(Severity::Error, DiagnosticKind::ReservedName, id,
            format!("'{stem_no_ext}' 是 Windows 保留名称"));
    }

    // 2. 非法字符
    for c in INVALID_CHARS {
        if name.contains(c) {
            result.add(Severity::Error, DiagnosticKind::InvalidCharacter, id,
                format!("名称包含非法字符 '{c}'"));
            break;
        }
    }

    // 3. 控制字符
    if name.chars().any(|c| c.is_control()) {
        result.add(Severity::Error, DiagnosticKind::InvalidCharacter, id, "名称包含控制字符".to_string());
    }

    // 4. 末尾空格或点
    if name.ends_with(' ') || name.ends_with('.') {
        result.add(Severity::Error, DiagnosticKind::InvalidCharacter, id, "名称不能以空格或点结尾".to_string());
    }

    // 5. 超长路径（>260 需启用长路径）
    if name.len() > 260 {
        result.add(Severity::Warning, DiagnosticKind::PathTooLong, id, "路径可能超过 MAX_PATH 限制".to_string());
    }

    result
}

/// 批量校验：检测重复名
pub fn validate_no_duplicates(names: &[(u64, String)]) -> ValidationResult {
    let mut result = ValidationResult::ok();
    let lower_names: Vec<(u64, String)> = names
        .iter()
        .map(|(id, n)| (*id, n.to_lowercase()))
        .collect();
    for i in 0..names.len() {
        for j in (i + 1)..names.len() {
            if lower_names[i].1 == lower_names[j].1 {
                result.add(Severity::Error, DiagnosticKind::DuplicateInPlan,
                    Some(names[i].0),
                    format!("'{}' 与 '{}' 冲突（大小写不敏感）",
                        names[i].1, names[j].1));
            }
        }
    }
    result
}
