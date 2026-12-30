//! 工具結果的網路說明（SA-336 裁決 9、NFR-073-04）：列出被擋的 `主機:埠`、原因與對應的設定鍵，
//! 並依實際出現的原因給建議（每種原因的建議不同，不一定是加入 allowedDomains）。

use crate::prompt_text::prompt_text;

use super::proxy::Blocked;
use super::rules::Reason;

/// 最多列出的筆數；其餘以「另 N 筆」表示。
const SHOWN: usize = 5;

/// 每種原因的建議（審查 3：strictAllowlist、allowManagedDomainsOnly、回送位址各自不同）。
pub fn hint(reason: Reason) -> &'static str {
    match reason {
        Reason::Denied => "主機在 sandbox.network.deniedDomains 中，拒絕清單優先；要允許就從 deniedDomains 移除",
        Reason::NotAllowed => "把主機加入 sandbox.network.allowedDomains",
        Reason::AwaitingUser => "The user is asked once your turn ends, and you are told if they allow it. Do not retry it outside the sandbox or look for another way around. Continue with what does not need it; if you need it, end your turn with one line asking the user to answer the sandbox prompt",
        Reason::Strict => "sandbox.network.strictAllowlist 為 true，只採用使用者層、managed、--settings 的允許清單；請在這些設定層加入 allowedDomains",
        Reason::ManagedOnly => "sandbox.network.allowManagedDomainsOnly 為 true，只承認 managed 設定的 allowedDomains；需要時由管理員把主機加入 managed 設定",
        Reason::PermissionDenied => "主機在 permissions.deny 的 SandboxNetworkAccess / WebFetch(domain:) 規則中，拒絕清單優先；請從 permissions.deny 移除對應規則",
        Reason::ClassifierDenied => "auto 模式的分類器拒絕這個主機；確定要連線時，把主機加入 sandbox.network.allowedDomains",
        Reason::ClassifierUnavailable => "auto 模式的分類器無法判斷（請求失敗，或一個命令連線的目標過多）；確定要連線時，把主機加入 sandbox.network.allowedDomains",
        Reason::LoopbackName => "名稱解析到回送或未指定位址：localhost 類名稱可以連回送位址，其他名稱不行；要連本機服務請用 localhost，或在 allowedDomains 列出 IP 字面值",
    }
}

/// 去重後的說明文字；沒有被擋的連線時回 `None`。
/// 主機名稱來自沙箱內的命令，經 `prompt_text` 處理後才顯示。
pub fn note(blocked: &[Blocked]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut reasons: Vec<Reason> = Vec::new();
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
        if !reasons.contains(&b.reason) {
            reasons.push(b.reason);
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
    text.push('。');
    for reason in reasons {
        text.push_str(hint(reason));
        text.push('。');
    }
    Some(text)
}

#[cfg(test)]
mod tests;
