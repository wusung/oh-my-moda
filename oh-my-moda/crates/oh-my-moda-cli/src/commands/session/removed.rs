/// FR-219-12：已移除的子命令。不建立工作階段，只在 stderr 印替代命令，結束碼 2。
pub(super) fn run(name: &str, replacement: &str) -> ! {
    eprintln!("error: 'ommd session {name}' was removed. Use: {replacement}");
    std::process::exit(2);
}
