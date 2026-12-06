/* shell.rs — Shell 集成（简化版，避免依赖低级 Shell API）
 *
 * 使用 windows crate 0.61.3
 */

use windows::core::PCWSTR;

/// 获取文件的版本信息（M2 实现，当前返回默认值）
pub fn get_version_info(path: &str) -> Option<VersionInfo> {
    let _ = path;
    Some(VersionInfo::default())
}

#[derive(Debug, Default, Clone)]
pub struct VersionInfo {
    pub file_version: String,
    pub product_version: String,
    pub product_name: String,
    pub company_name: String,
    pub description: String,
    pub copyright: String,
}

/// 删除到回收站
pub fn delete_to_recycle_bin(paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        wide_list.extend(p.encode_utf16());
        wide_list.push(0);
    }
    wide_list.push(0);

    use windows::Win32::UI::Shell::{
        SHFileOperationW, FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT,
        SHFILEOPSTRUCTW, FILEOPERATION_FLAGS,
    };

    let mut op = SHFILEOPSTRUCTW {
        hwnd: windows::Win32::Foundation::HWND::default(),
        wFunc: FO_DELETE,
        pFrom: PCWSTR(wide_list.as_ptr()),
        pTo: PCWSTR::null(),
        fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_SILENT.0) as u16,
        fAnyOperationsAborted: windows::core::BOOL::default(),
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: PCWSTR::null(),
    };
    let r = unsafe { SHFileOperationW(&mut op) };
    if r != 0 {
        return Err(format!("SHFileOperation 错误码: {r}"));
    }
    Ok(())
}

/// 在资源管理器中打开文件夹（不含选中，M2 增强）
pub fn open_folder_and_select(path: &str) -> Result<(), String> {
    let parent = std::path::Path::new(path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    let wide: Vec<u16> = parent.encode_utf16().chain(std::iter::once(0)).collect();
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = "explorer.exe".encode_utf16().chain(std::iter::once(0)).collect();
    let params: Vec<u16> = parent.encode_utf16().chain(std::iter::once(0)).collect();
    let r = unsafe { windows::Win32::UI::Shell::ShellExecuteW(
        None,
        PCWSTR(verb.as_ptr()),
        PCWSTR(file.as_ptr()),
        PCWSTR(params.as_ptr()),
        None,
        SW_SHOWNORMAL,
    )};
    let _ = r;
    Ok(())
}

/// 获取下载目录
pub fn downloads_dir() -> Result<String, String> {
    let profile = std::env::var("USERPROFILE").map_err(|_| "无法获取用户主目录".to_string())?;
    if profile.is_empty() {
        return Err("用户主目录为空".into());
    }
    Ok(format!("{profile}\\Downloads"))
}
