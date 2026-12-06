/// CLI 入口：解析命令行参数并分发到对应功能
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = renamer_cli::run(&args);
    std::process::exit(code);
}
