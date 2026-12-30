//! 沙箱擋下未列入的主機後，在閒置的提示列詢問使用者（SA-336 批次 2b，REQ-073 FR-073-03）。
//!
//! 只在固定底部區顯示、只接受 Ctrl+X 加一個按鍵，打字與貼上都不會變成回答。
//! 沒有逾時：連線早已被拒絕，不回答就維持拒絕。送出訊息、中斷回合或換會話時放棄詢問。

#![cfg_attr(not(unix), allow(dead_code))] // 閒置讀鍵只有 Unix 有

use super::auto_recap::AutoRecap;
use super::submission::{Origin, Submission};
use oh_my_moda_agent::network_asks::{question, Answer, SessionRules};
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::bottom_bar;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const CTRL_X: u8 = 0x18;

fn rules(agent: &Arc<Mutex<Agent>>) -> SessionRules {
    agent.lock().unwrap_or_else(|e| e.into_inner()).session_rules.clone()
}

/// 互動會話開始時呼叫：終端支援固定底部區、能讀按鍵時，才登記要詢問的主機。
pub(super) fn enable(agent: &Agent) {
    if cfg!(unix) && bottom_bar::space_available().is_some() {
        agent.session_rules.asks.enable();
    }
}

/// 使用者送出 `input` 時呼叫：放棄還沒回答的詢問（與 Claude Code 相同）。原樣回傳 `input`。
pub(super) fn on_message<'a>(input: &'a str, agent: &Arc<Mutex<Agent>>) -> &'a str {
    if !input.is_empty() {
        close(agent);
    }
    input
}

/// 放棄還沒回答的詢問，等同拒絕。
pub(super) fn close(agent: &Arc<Mutex<Agent>>) {
    rules(agent).asks.close();
}

/// 換到另一個會話：「本次會話」的同意不沿用。
pub(super) fn forget_session(agent: &Arc<Mutex<Agent>>) {
    rules(agent).forget_session_network();
}

/// 使用者允許後，開新回合告知模型。
pub(super) async fn deliver(handler: &SlashCommandHandler, agent: &Arc<Mutex<Agent>>, session: Option<Uuid>, recap: &mut AutoRecap) {
    let notices = rules(agent).asks.take_notices();
    for notice in notices {
        let mut model_error = false;
        super::handle_input_line(&notice, Submission { earlier: Vec::new(), contexts: Vec::new(), origin: Origin::Notice }, handler, agent, session, recap, &mut model_error).await;
    }
}

/// 沒有固定底部區（終端太小）而無法詢問：放棄詢問並說明，回傳是否印了說明。
pub(super) fn explain_unasked(agent: &Arc<Mutex<Agent>>) -> bool {
    let asks = rules(agent).asks;
    asks.settle();
    let hosts = asks.close();
    if hosts.is_empty() {
        return false;
    }
    println!(
        "\r\x1b[2K沙箱擋下：{}。終端太小，無法詢問；請放大終端後重新執行，或把主機加入 sandbox.network.allowedDomains。",
        hosts.join("、")
    );
    true
}

/// 按鍵的處理結果。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// 不是回答，照常處理。
    Pass,
    /// 已處理。
    Used,
    /// 已允許：要開新回合。
    Allowed,
}

/// 等待輸入期間的詢問。
pub(super) struct Asking {
    rules: SessionRules,
    /// 專案層的規則有作用時才提供永久允許；管理員鎖定沙箱時存了也沒有作用（FR-073-09）。
    can_save: bool,
    /// 剛按過 Ctrl+X。
    chord: bool,
    /// 畫面上完整顯示著哪一台主機的詢問。
    shown: Option<String>,
}

impl Asking {
    pub(super) fn start(agent: &Arc<Mutex<Agent>>) -> Self {
        let guard = agent.lock().unwrap_or_else(|e| e.into_inner());
        Self::new(guard.session_rules.clone(), !guard.settings.sandbox_locked)
    }

    fn new(rules: SessionRules, can_save: bool) -> Self {
        rules.asks.settle();
        Self { rules, can_save, chord: false, shown: None }
    }

    /// 更新畫面上的詢問。沒有完整顯示時不接受回答。
    pub(super) fn show(&mut self) {
        let host = self.rules.asks.current();
        let text = host.as_deref().map(|host| (question(host), keys(self.can_save).to_string()));
        self.shown = host.filter(|_| bottom_bar::set_question(text));
    }

    /// 處理一次讀到的按鍵：必須正好是 Ctrl+X，或接著（或同時送達）的一個按鍵。
    pub(super) fn press(&mut self, bytes: &[u8]) -> Press {
        let Some(host) = self.shown.clone() else { return Press::Pass };
        let chord = std::mem::take(&mut self.chord);
        let (key, together) = match bytes {
            [CTRL_X] => {
                self.chord = true;
                return Press::Used;
            }
            [CTRL_X, key] => (*key, true),
            [key] if chord => (*key, false),
            _ => return Press::Pass,
        };
        let answer = match key {
            b'y' if self.can_save => Answer::Always,
            b'o' => Answer::Session,
            b'd' => Answer::Deny,
            _ if together => return Press::Used,
            _ => return Press::Pass,
        };
        self.shown = None;
        let line = self.rules.answer_network(&host, answer, &std::env::current_dir().unwrap_or_default());
        bottom_bar::set_question(None);
        bottom_bar::note(&oh_my_moda_agent::terminal_text::for_stdout(&line));
        if answer == Answer::Deny { Press::Used } else { Press::Allowed }
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        bottom_bar::set_question(None);
    }
}

/// 按鍵說明；最後一段說明允許的範圍。
fn keys(can_save: bool) -> &'static str {
    if can_save {
        "ctrl+x y always · ctrl+x o this session · ctrl+x d deny · covers all ports"
    } else {
        "ctrl+x o this session · ctrl+x d deny · covers all ports"
    }
}

#[cfg(test)]
mod tests;
