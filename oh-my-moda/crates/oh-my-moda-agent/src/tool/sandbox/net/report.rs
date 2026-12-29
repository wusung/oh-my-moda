//! 工具結果的網路說明（SA-336 裁決 9、NFR-073-04）：列出被擋的 `主機:埠`、原因與對應的設定鍵。

use crate::prompt_text::prompt_text;

use super::proxy::Blocked;

/// 最多列出的筆數；其餘以「另 N 筆」表示。
const SHOWN: usize = 5;

/// 去重後的說明文字；沒有被擋的連線時回 `None`。
/// 主機名稱來自沙箱內的命令，經 `prompt_text` 處理後才顯示。
pub fn note(blocked: &[Blocked]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for b in blocked {
        let line = format!(
            "{}（{}；{}）",
            prompt_text("", &format!("{}:{}", b.host, b.port)).trim(),
            b.reason.text(),
            b.reason.key()
        );
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return None;
    }
    let more = lines.len().saturating_sub(SHOWN);
    let mut text = format!("沙箱網路擋下：{}", lines.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("、"));
    if more > 0 {
        text.push_str(&format!("，另 {more} 筆"));
    }
    text.push_str("。要允許時，把主機加入 sandbox.network.allowedDomains；被拒絕清單擋下時請移出 deniedDomains。");
    Some(text)
}
