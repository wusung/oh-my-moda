/// 將命令列參數收集為 UTF-8 String。`std::env::args()` 會在遇到非 UTF-8
/// 參數時 panic（exit 101），此處改用 `args_os()` 並於編碼錯誤時印出說明
/// 並以非零結束碼退出，不崩潰、不送請求。
pub(crate) fn collect_args_utf8() -> Vec<String> {
    std::env::args_os()
        .map(|arg| {
            arg.into_string().unwrap_or_else(|os_string| {
                eprintln!(
                    "ommd: error: command-line argument is not valid UTF-8: {}",
                    os_string.to_string_lossy()
                );
                std::process::exit(1);
            })
        })
        .collect()
}
