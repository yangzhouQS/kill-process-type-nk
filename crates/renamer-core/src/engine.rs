/* engine.rs — 规则栈执行、两阶段预览、校验、冲突修正
 *
 * 核心流程（ADR-8）：
 *   阶段一：逐条目独立变换 stem（纯函数规则可并行）
 *   阶段二：组装最终路径（自顶向下，双累积器）
 *   阶段三：生成 exec_target（当前父路径 + 新 stem）
 *   阶段四：按后序排序（= 执行顺序）
 *
 * 执行与撤销：
 *   执行：按后序（先子后父）
 *   撤销：逆序（先父后子）[实测]
 */

use std::collections::HashMap;

use camino::Utf8PathBuf;

use crate::model::{
    Diagnostic, DiagnosticKind, EntryId, EntryKind, FileEntry, Operation, RenamePlan, RuleNode,
    Severity, Step,
};
use crate::rules;

/// 规则栈执行的上下文
pub struct FileContext<'a> {
    pub old_path: &'a Utf8PathBuf,
    pub is_dir: bool,
    pub index_in_list: usize,
}

/// 对单个 stem 应用一条规则
pub fn apply_one_rule(stem: &str, rule: &crate::rules::Rule) -> String {
    match rule {
        crate::rules::Rule::Insert(r) => rules::apply_insert(stem, r),
        crate::rules::Rule::Delete(r) => rules::apply_delete(stem, r),
        crate::rules::Rule::Remove(r) => rules::apply_remove(stem, r),
        crate::rules::Rule::Replace(r) => rules::apply_replace(stem, r),
        crate::rules::Rule::Regex(r) => { /* regex handled by fancy-regex layer */ let _ = r; stem.to_string() },
        crate::rules::Rule::Strip(r) => rules::apply_strip(stem, r),
        crate::rules::Rule::Case(r) => rules::apply_case(stem, r),
        crate::rules::Rule::CleanUp(r) => rules::apply_clean_up(stem, r),
        crate::rules::Rule::Padding(r) => rules::apply_padding(stem, r),
        crate::rules::Rule::Serialize(r) => rules::apply_serialize(stem, 1, r),
        crate::rules::Rule::Randomize(_) => stem.to_string(), // 需要随机源
        crate::rules::Rule::Rearrange(r) => rules::apply_rearrange(stem, r),
        crate::rules::Rule::Extension(r) => rules::apply_extension_rule(stem, "", r),
        crate::rules::Rule::Translit(r) => rules::apply_translit(stem, &r.table, r.reverse),
        crate::rules::Rule::ReformatDate(r) => {
            rules::apply_reformat_date(stem, &r.find_formats, &r.to_format)
        }
        crate::rules::Rule::UserInput(_) => stem.to_string(),
        crate::rules::Rule::Script(_) => stem.to_string(), // 脚本由 script crate 处理
    }
}

/// 对 stem 应用完整规则栈（自上而下）
pub fn apply_rule_stack(stem: &str, rules: &[RuleNode]) -> String {
    let mut s = stem.to_string();
    for node in rules {
        if !node.enabled {
            continue;
        }
        s = apply_one_rule(&s, &node.rule);
    }
    s
}

// ---------------------------------------------------------------- 阶段二

/// 文件夹改写表：旧完整路径 -> 新完整路径
pub type DirRewrites = HashMap<Utf8PathBuf, Utf8PathBuf>;

/// 阶段二：双累积器路径组装（核心实现）
///
/// `rewrites` 以**旧完整路径**为键。遍历时维护两个累积器：
/// - `old_acc`：始终在旧坐标系累加，仅用于查表
/// - `new_acc`：输出路径
///
/// [实测] 单累积器版本在替换过一次后就切换到新坐标系，导致后续查表全部落空。
pub fn assemble_final(
    old_path: &Utf8PathBuf,
    new_stem: &str,
    is_dir: bool,
    rewrites: &DirRewrites,
) -> Utf8PathBuf {
    let comps: Vec<_> = old_path.components().collect();
    let mut old_acc = Utf8PathBuf::new();
    let mut new_acc = Utf8PathBuf::new();

    let n = comps.len();
    for (i, c) in comps.iter().enumerate() {
        let component = c.as_str();
        old_acc.push(component);
        if i + 1 == n {
            // 最后一个组件：这是本条目自己的 stem（可能带 ext）
            let mut name = new_stem.to_string();
            if !is_dir {
                if let Some(e) = old_path.extension() {
                    name.push('.');
                    name.push_str(&e.to_string());
                }
            }
            new_acc.push(&name);
        } else {
            // 目录段：查改写表
            match rewrites.get(&old_acc) {
                Some(new_dir) => new_acc.push(new_dir.as_str()),
                None => new_acc.push(component),
            }
        }
    }
    new_acc
}

/// 生成执行目标：当前父路径 + 新 stem（不包含祖先的新名字）
pub fn make_exec_target(old_path: &Utf8PathBuf, new_stem: &str, is_dir: bool) -> Utf8PathBuf {
    let parent = old_path.parent().unwrap_or(old_path);
    let mut name = new_stem.to_string();
    if !is_dir {
        if let Some(e) = old_path.extension() {
            name.push('.');
            name.push_str(&e.to_string());
        }
    }
    parent.join(&name)
}

/// 生成预览结果
pub fn compute_preview(entry: &FileEntry, rewrites: &DirRewrites) -> (Utf8PathBuf, Utf8PathBuf) {
    let stem = entry.stem();
    let final_path = assemble_final(&entry.path, &stem, entry.is_dir, rewrites);
    let exec_target = make_exec_target(&entry.path, &stem, entry.is_dir);
    (final_path, exec_target)
}

// ---------------------------------------------------------------- 排序

/// 后序排序索引：子项先于父项；同层文件先于文件夹；同层同类按名称升序
pub fn post_order_sort(entries: &mut [FileEntry]) {
    entries.sort_by(|a, b| {
        b.depth
            .cmp(&a.depth) // 深的先
            .then_with(|| a.is_dir.cmp(&b.is_dir)) // 文件先于文件夹
            .then_with(|| a.path.cmp(&b.path)) // 名称升序
    });
}

/// 深度优先后序索引：返回按后序排列的索引列表
pub fn post_order_indices(count: usize) -> Vec<usize> {
    (0..count).collect() // 由调用方按树结构填充
}