//! 以選單詢問時的標題、內容、問題與選項（REQ-316 FR-316-08～11，SA-355）。
//!
//! 內容印在對話區，縮排規則同 [`super`]：標題在行首，原因縮排 1 格，不可信的內容從 4 格開始，因此無法冒充它們。
//! 問題、選項與按鍵提示由固定底部區畫出，不在內容可到達的位置。

use crate::tool::sandbox::unsandboxed;
use super::body::{Body, CONTINUATION};
use super::{finish, FileChange, Request, Screen};
use crate::prompt_text::{fold_rows, visible_inline, Row, INDENT};
use oh_my_moda_config::permission_rules::bash::typed_rule;
use oh_my_moda_ui::stdin_gate::menu::{Chosen, Input, Menu};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// 選項的意義；呼叫端只看意義，不看編號。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    Yes,
    /// 核准並切換為 accept edits，限本次會話（FR-316-10）。
    AcceptEdits,
    /// 本次會話允許讀取這個目錄，不存檔。
    ReadDir(PathBuf),
    /// 核准並存下這些 allow 規則（Bash 一條或多條、WebFetch 主機、MCP 工具）；一次寫入檔案（SA-355 B2b）。
    SaveRule(Vec<String>),
    /// 核准這一次，並切換為 auto 模式（限本次會話；FR-316-10）。
    AutoMode,
    /// 不執行，並中斷回合（FR-316-23）。
    No,
}

/// 這次詢問可以提供的「不再詢問」類選項，由呼叫端依工具、路徑與規則判定。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Offers {
    /// 寫入工作目錄內、不受保護的路徑：提供切換 accept edits。
    pub accept_edits: Option<PathBuf>,
    /// 讀取工作目錄外的目錄：提供本次會話允許讀取。
    pub read_dir: Option<PathBuf>,
    /// 存規則的選項：選項文字與要存的規則，由同一處產生（FR-316-12，畫面與存檔不會不一致）。
    pub save_rule: Option<SaveRule>,
    /// Bash 的一般詢問：提供「切換 auto 模式」（FR-316-10；條件見 `offers_for`）。
    pub auto: bool,
}

/// 「不再詢問」類選項：畫面文字與存入的規則（一條或多條；SA-355 B2b）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaveRule {
    pub label: String,
    pub rules: Vec<String>,
}

/// 選項可以輸入的文字：Yes 與 No 是附加說明；只存一條 Bash 規則時可以修改規則（FR-316-21、22）。
fn input_for(answer: &Answer) -> Input {
    match answer {
        Answer::Yes | Answer::No => Input::Amend(String::new()),
        Answer::SaveRule(rules) => match rules.as_slice() {
            [rule] => rule.strip_prefix("Bash(").and_then(|s| s.strip_suffix(')')).map_or(Input::None, |text| Input::Rule {
                prefix: "Yes, and don't ask again for: ".to_string(),
                text: text.to_string(),
            }),
            _ => Input::None,
        },
        _ => Input::None,
    }
}

/// 一次核准詢問的選單。
pub(crate) struct Dialog {
    title: &'static str,
    pub menu: Menu,
    answers: Vec<Answer>,
}

impl Dialog {
    /// 選項順序：`Yes`、可選的第 2 項（存規則）、可選的 auto、`No`（FR-316-10，`No` 一律最後）。
    pub fn new(request: &Request, offers: &Offers) -> Self {
        let (title, question) = heading(request);
        let mut choices: Vec<(String, Answer)> = vec![("Yes".to_string(), Answer::Yes)];
        if offers.accept_edits.is_some() {
            choices.push(("Yes, and switch to accept edits for this session (shift+tab)".to_string(), Answer::AcceptEdits));
        }
        if let Some(dir) = &offers.read_dir {
            let text = visible_inline(&dir.display().to_string());
            choices.push((format!("Yes, allow reading from {text} during this session"), Answer::ReadDir(dir.clone())));
        }
        if let Some(SaveRule { label, rules }) = &offers.save_rule {
            choices.push((label.clone(), Answer::SaveRule(rules.clone())));
        }
        if offers.auto {
            choices.push(("Yes, and switch to auto mode".to_string(), Answer::AutoMode));
        }
        choices.push(("No".to_string(), Answer::No));
        let back_tab = choices.iter().position(|(_, answer)| *answer == Answer::AcceptEdits);
        let options = choices.iter().map(|(label, _)| label.clone()).collect();
        let inputs = choices.iter().map(|(_, answer)| input_for(answer)).collect();
        let answers = choices.into_iter().map(|(_, answer)| answer).collect();
        // 主對話的 Bash 詢問：游標在第 1 項（Yes）時 Shift+Tab 開始輸入附加說明。
        let amend_on_back_tab = (request.tool == "bash").then_some(0);
        Self { title, menu: Menu { question, options, back_tab, amend_on_back_tab, inputs, ..Menu::default() }, answers }
    }

    /// 第 `chosen` 項的意義；沒有這一項時視為拒絕。
    pub fn answer(&self, chosen: usize) -> Answer {
        self.answers.get(chosen).cloned().unwrap_or(Answer::No)
    }

    /// 選定項目的意義與附加說明。修改過的規則就是要存的規則，不當成說明；清空時只核准這一次。
    pub fn resolve(&self, chosen: Chosen) -> (Answer, Option<String>) {
        if !matches!(self.menu.inputs.get(chosen.item), Some(Input::Rule { .. })) {
            return (self.answer(chosen.item), chosen.text);
        }
        // 選單送出前已用 `typed_rule` 檢查過；仍然無效時不存檔。
        let rule = chosen.text.and_then(|text| typed_rule(&text).ok());
        (rule.map_or(Answer::Yes, |rule| Answer::SaveRule(vec![rule])), None)
    }

    /// 選單上方的內容是否沒有完整顯示（有省略）。省略時不提供「不再詢問」（FR-316-11、D-184）。
    pub fn omits(&self, label: &str, request: &Request, screen: Screen) -> bool {
        self.render(label, request, screen).1
    }

    /// 選單上方的內容，以換行結尾。`screen.height` 是選單以外的列數；`label` 為詢問的由來。
    pub fn content(&self, label: &str, request: &Request, screen: Screen) -> String {
        self.render(label, request, screen).0
    }

    /// 內容文字與是否有省略。
    fn render(&self, label: &str, request: &Request, screen: Screen) -> (String, bool) {
        let mut body = Body::new(screen.width);
        body.lines.push(self.title.to_string());
        // D-400（FR-307-02）：折行而不省略，主機的尾段一定看得到。
        let fetch = request.tool == "webfetch";
        if fetch {
            body.push(host_rows(request.args, screen.width));
        }
        if let Some(change) = request.change {
            body.push(fold_rows(INDENT, change.path(), CONTINUATION, screen.width));
            change.show(&mut body);
        } else if let Some(command) = request.args.get("command").and_then(Value::as_str).filter(|_| request.tool == "bash") {
            body.push(fold_rows(INDENT, command, CONTINUATION, screen.width));
        } else {
            if self.title == TOOL_USE {
                body.push(fold_rows(&format!("{INDENT}tool: "), request.tool, CONTINUATION, screen.width));
            }
            body.parameters(request.tool, request.args);
            if request.tool.starts_with("mcp__") && !request.about.is_empty() {
                body.about(request.about);
            }
        }
        // 標題已說明要核准什麼；只留下由來（分類器、hook）。
        let origin = label.strip_suffix("Permission required for: ").unwrap_or(label);
        let why = fold_rows(&format!(" {origin}"), request.reason, CONTINUATION, screen.width);
        // 結尾的換行另佔一列，與選單隔開。
        let screen = Screen { height: screen.height.saturating_sub(1), ..screen };
        // 超過畫面高度時標題下的主機行會捲出畫面，原因列之前再印一次。
        if fetch && body.lines.len() + why.len() > screen.height {
            body.push(host_rows(request.args, screen.width));
        }
        body.push(why);
        let omitted = body.omitted;
        (finish(body, self.title, None, screen) + "\n", omitted)
    }
}

/// `webfetch` 的主機行（D-400）：折行而不省略，主機的尾段一定看得到。
fn host_rows(args: &Value, width: usize) -> Vec<Row> {
    let line = format!("the model wants to fetch content from {}", super::fetch_host(args));
    fold_rows(INDENT, &line, CONTINUATION, width)
}

const TOOL_USE: &str = "Tool use";
const PROCEED: &str = "Do you want to proceed?";

/// 標題與問題（FR-316-08）。`write`、`edit` 的參數不完整時，不說會改哪個檔案。
fn heading(request: &Request) -> (&'static str, String) {
    if let Some(change) = request.change {
        let name = file_name(change);
        let question = match change.action() {
            "Create file" => format!("Do you want to create {name}?"),
            "Overwrite file" => format!("Do you want to overwrite {name}?"),
            _ => format!("Do you want to make this edit to {name}?"),
        };
        return (change.action(), question);
    }
    match request.tool {
        "bash" if unsandboxed::requested(request.tool, request.args) => ("Bash command · unsandboxed", PROCEED.to_string()),
        "bash" => ("Bash command", PROCEED.to_string()),
        "read" => ("Read file", PROCEED.to_string()),
        "webfetch" => ("Fetch", "Do you want to allow the model to fetch this content?".to_string()),
        _ => (TOOL_USE, PROCEED.to_string()),
    }
}

/// 完整路徑已列在內容，問題只寫檔名。
fn file_name(change: &FileChange) -> String {
    let name = Path::new(change.path()).file_name().map(|name| name.to_string_lossy().into_owned());
    visible_inline(&name.unwrap_or_else(|| change.path().to_string()))
}

#[cfg(test)]
mod tests;
