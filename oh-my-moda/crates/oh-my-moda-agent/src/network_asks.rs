//! 沙箱命令連到未列入的主機時，回合結束後詢問使用者（SA-336 批次 2b，REQ-073 FR-073-03）。
//!
//! 命令不等待回答：proxy 先拒絕連線並在這裡登記主機，回合結束後由互動介面逐一詢問。
//! 只有互動介面呼叫 [`NetworkAsks::enable`] 後才會登記；`-p`、遠端會話、子代理與背景命令都不登記，一律拒絕。
//! 同意只加入本次會話的規則（與 `.claude/settings.local.json`），不改變判斷順序：
//! 拒絕清單、`strictAllowlist`、`allowManagedDomainsOnly` 仍然優先。

pub use crate::session_rules::SessionRules;
use crate::session_rules::save_in_project;
use std::net::IpAddr;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// 等待詢問的主機數上限；超過的直接拒絕，避免一個命令產生大量詢問。
const MAX_HOSTS: usize = 20;
/// 規則寫法的前綴；結尾為 `)`。
const RULE_PREFIX: &str = "SandboxNetworkAccess(domain:";

/// 等待使用者決定的主機。複製出去的值共用同一份內容。
#[derive(Debug, Clone, Default)]
pub struct NetworkAsks(Arc<Mutex<State>>);

#[derive(Debug, Default)]
struct State {
    enabled: bool,
    /// 已開始的回合數。
    turns: u64,
    /// 回合進行中；開始詢問後為 `false`，之後才被擋下的連線不再加入。
    open: bool,
    /// 正規化後的名稱，依登記順序。
    hosts: Vec<String>,
    /// 只在本次會話允許、換會話時要移除的規則。
    session_only: Vec<String>,
    /// 允許後要告知模型的內容。
    notices: Vec<String>,
}

/// 使用者的回答。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// 永久允許（寫入專案的 `.claude/settings.local.json`）。
    Always,
    /// 本次會話允許。
    Session,
    Deny,
}

/// 一個命令登記主機的資格；只在取得它的那個回合內有效。
#[derive(Debug, Clone)]
pub(crate) struct Ticket {
    asks: NetworkAsks,
    turn: u64,
}

impl Ticket {
    /// 登記 `host`（正規化後的名稱），回傳是否會詢問。同一主機只登記一次。
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) fn offer(&self, host: &str) -> bool {
        let mut state = self.asks.lock();
        if !state.open || state.turns != self.turn {
            return false;
        }
        if state.hosts.iter().any(|known| known == host) {
            return true;
        }
        if state.hosts.len() >= MAX_HOSTS {
            return false;
        }
        state.hosts.push(host.to_string());
        true
    }
}

impl NetworkAsks {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 由能在回合結束後詢問的互動介面呼叫。
    pub fn enable(&self) {
        self.lock().enabled = true;
    }

    /// 主會話的回合開始。先前還沒回答的主機保留（例如 `/goal` 自動接續的回合）。
    pub(crate) fn begin_turn(&self) {
        let mut state = self.lock();
        state.turns += 1;
        state.open = state.enabled;
    }

    /// 目前回合的登記資格；無法詢問時為 `None`。
    pub(crate) fn ticket(&self) -> Option<Ticket> {
        let state = self.lock();
        state.open.then(|| Ticket { asks: self.clone(), turn: state.turns })
    }

    /// 回合結束、開始詢問：不再接受新的登記。
    pub fn settle(&self) {
        self.lock().open = false;
    }

    /// 現在要詢問的主機；較晚登記的先問（與 Claude Code 相同）。
    pub fn current(&self) -> Option<String> {
        self.lock().hosts.last().cloned()
    }

    /// 放棄所有還沒回答的詢問，等同拒絕；之後重新執行命令會再詢問。
    pub fn close(&self) -> Vec<String> {
        std::mem::take(&mut self.lock().hosts)
    }

    /// 取出要告知模型的內容。
    pub fn take_notices(&self) -> Vec<String> {
        std::mem::take(&mut self.lock().notices)
    }
}

impl SessionRules {
    /// 本次會話允許沙箱連線的網域。只採用 `SandboxNetworkAccess`：
    /// WebFetch 詢問的「不再詢問」沒有提到沙箱，在本次會話內不放寬沙箱網路。
    pub(crate) fn network_domains(&self) -> Vec<String> {
        let domain = |rule: &String| Some(rule.strip_prefix(RULE_PREFIX)?.strip_suffix(')')?.to_string());
        self.rules().iter().filter_map(domain).collect()
    }

    /// 套用對 `host` 的回答，回傳要顯示的一行（存檔失敗時多一行原因）。`cwd` 決定存檔位置。
    /// `host` 不是等待中的主機時不做任何事。
    pub fn answer_network(&self, host: &str, answer: Answer, cwd: &Path) -> String {
        {
            let mut state = self.asks.lock();
            let Some(at) = state.hosts.iter().position(|known| known == host) else { return String::new() };
            state.hosts.remove(at);
        }
        let target = target(host);
        if answer == Answer::Deny {
            return format!("  ⎿  Blocked {target}");
        }
        let rule = format!("{RULE_PREFIX}{})", bracketed(host));
        self.add(&rule); // 一定先在本次會話生效
        self.asks.lock().notices.push(format!(
            "The network filter now allows \"{}\". You may retry what it blocked. Part of a command may have run already.",
            bracketed(host)
        ));
        let mut shown = format!("  ⎿  ✔ Allowed {target} for this session");
        if answer == Answer::Always {
            match save_in_project(cwd, std::slice::from_ref(&rule)) {
                Ok(warning) => {
                    let warning = warning.map(|w| format!("\n     {w}")).unwrap_or_default();
                    return format!("  ⎿  ✔ Always allowed {target} in this project{warning}");
                }
                Err(reason) => shown.push_str(&format!("\n     {reason}")),
            }
        }
        self.asks.lock().session_only.push(rule);
        shown
    }

    /// 換到另一個會話：移除只在本次會話允許的主機，以及還沒處理的詢問。
    pub fn forget_session_network(&self) {
        let rules = {
            let mut state = self.asks.lock();
            state.hosts.clear();
            state.notices.clear();
            std::mem::take(&mut state.session_only)
        };
        self.remove(&rules);
    }
}

/// 詢問文字。名稱已正規化，只含英數字、`.`、`-`、`_`，或是標準寫法的 IP 位址。
pub fn question(host: &str) -> String {
    format!("Allow {} in the sandbox?", target(host))
}

/// 畫面上的對象，須與實際允許的範圍一致：主機名稱與 IP 位址都包含所有連接埠。
fn target(host: &str) -> String {
    if host == "localhost" {
        return "all local ports".to_string();
    }
    let shown = bracketed(&crate::prompt_text::visible_inline(host));
    match host.parse::<IpAddr>() {
        Ok(ip) if ip.is_loopback() || ip.is_unspecified() => format!("all ports of {shown}"),
        _ => shown,
    }
}

/// IPv6 位址加上方括號；規則中不加的話，會與連接埠的寫法混淆。
fn bracketed(host: &str) -> String {
    if host.contains(':') { format!("[{host}]") } else { host.to_string() }
}

#[cfg(test)]
mod tests;
