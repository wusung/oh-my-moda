//! REQ-016 FR-016-06：`--print "/debug"` 本地顯示偵錯模式狀態（是否啟用、類別過濾器、
//! 輸出位置），不送模型；互動模式的 `/debug` 走 slash command 清單，輸出相同。

/// prompt 去頭尾空白後為 `/debug` 時印出狀態並 exit 0；否則直接返回。
pub(super) fn handle(prompt: &str) {
    if prompt.trim() != "/debug" {
        return;
    }
    print!("{}", oh_my_moda_config::debug::status());
    use std::io::Write;
    let _ = std::io::stdout().flush();
    std::process::exit(0);
}
