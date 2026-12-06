/* renamer-cli — CLI 子命令实现 */

/// CLI 入口，返回退出码
pub fn run(args: &[String]) -> i32 {
    if args.len() < 2 {
        print_usage();
        return 0;
    }
    match args[1].as_str() {
        "--version" | "/version" => {
            println!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            0
        }
        "/list" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or(".");
            cli_list(path);
            0
        }
        "/ports" => {
            println!("端口功能即将推出");
            0
        }
        "/kill" => {
            println!("终止功能即将推出");
            0
        }
        "/ai" => {
            println!("AI 功能即将推出");
            0
        }
        "preview" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or(".");
            let preset = args.get(3).map(|s| s.as_str()).unwrap_or("");
            cli_preview(path, preset);
            0
        }
        "rename" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or(".");
            let preset = args.get(3).map(|s| s.as_str()).unwrap_or("");
            cli_rename(path, preset);
            0
        }
        _ => {
            eprintln!("未知命令: {}", args[1]);
            print_usage();
            1
        }
    }
}

fn print_usage() {
    println!("用法:");
    println!("  renamer /list <dir>                列出进程");
    println!("  renamer /ports                     端口监听");
    println!("  renamer /kill <pid>...             终止进程");
    println!("  renamer /ai scan                   AI 风险扫描");
    println!("  renamer --version                  版本号");
    println!("  renamer preview <dir> [preset]     预览重命名");
    println!("  renamer rename <dir> [preset]      执行重命名");
}

fn cli_list(path: &str) {
    use renamer_services::scan::{scan_directory, ScanFilters};
    let filters = ScanFilters::default();
    let dir = camino::Utf8PathBuf::from(path);
    let result = scan_directory(&dir, &filters, 1);
    println!("{:<40} {:<12} {:<6}", "PATH", "SIZE", "TYPE");
    for entry in &result.entries {
        println!(
            "{:<40} {:<12} {:<6}",
            entry.path,
            format!("{}B", entry.props.size),
            if entry.is_dir { "dir" } else { "file" }
        );
    }
    println!("共 {} 项", result.entries.len());
}

fn cli_preview(path: &str, preset_name: &str) {
    use renamer_services::preset::load_preset;
    use renamer_services::scan::{scan_directory, ScanFilters};
    let dir = camino::Utf8PathBuf::from(path);
    let filters = if preset_name.is_empty() {
        ScanFilters::default()
    } else {
        match load_preset(std::path::Path::new(preset_name)) {
            Ok(p) => p
                .filters
                .map(|f| ScanFilters {
                    include: f.include,
                    exclude: f.exclude,
                    recursive: f.recursive,
                    include_folders: false,
                    include_hidden: false,
                    include_system: false,
                    include_root: false,
                })
                .unwrap_or_default(),
            Err(e) => {
                eprintln!("预设加载失败: {e}");
                return;
            }
        }
    };
    let result = scan_directory(&dir, &filters, 1);
    println!("扫描到 {} 项", result.entries.len());
    for entry in &result.entries {
        println!("  {}", entry.path);
    }
}

fn cli_rename(path: &str, preset_name: &str) {
    println!("rename 功能即将完整实现（当前请使用 GUI）");
    let _ = (path, preset_name);
}
