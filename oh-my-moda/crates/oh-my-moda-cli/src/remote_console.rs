//! `--remote-control` 伺服器的本機控制台：開放工具與核准每次工具呼叫（REQ-047 FR-047-06～10）。
//!
//! 只有伺服器終端機的輸入能開放工具或核准；網路送來的文字只會被顯示，不會被解讀成指令。
//! 連線編號與請求編號不重複使用，回答必須附上請求編號，因此較早輸入的 `y` 不會核准後來的請求。
//! 開放只對一條連線有效：斷線、被接管、開新對話或伺服器重新啟動之後都要重新開放。

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::{oneshot, watch};

mod command;
pub mod terminal;

use command::Command;

/// 等待回答的期限，與 Claude Code 相同。
pub const ANSWER_WITHIN: Duration = Duration::from_secs(5 * 60);

/// 一次請求的結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Approved,
    Refused,
    /// 期限內沒有人回答。
    TimedOut,
    /// 工具沒有開放，或在等待期間關閉。
    ToolsOff,
}

struct Connection {
    peer: String,
    /// 本機使用者是否已開放工具。
    tools: watch::Sender<bool>,
}

struct Request {
    connection: u64,
    tool: String,
    answer: oneshot::Sender<Outcome>,
}

#[derive(Default)]
struct State {
    /// 終端機的輸入已結束，之後沒有人能回答。
    closed: bool,
    last_connection: u64,
    last_request: u64,
    connections: BTreeMap<u64, Connection>,
    requests: BTreeMap<u64, Request>,
}

type Print = Box<dyn Fn(&str) + Send + Sync>;

/// 一個伺服器的控制台。
pub struct Console {
    state: Mutex<State>,
    print: Print,
    answer_within: Duration,
}

impl Console {
    /// `print` 印出一段文字（不含結尾換行）；呼叫時持有鎖，不可再呼叫控制台。
    pub fn new(print: Print, answer_within: Duration) -> Arc<Self> {
        Arc::new(Self { state: Mutex::default(), print, answer_within })
    }

    /// 登記一條通過授權的連線；工具預設關閉（FR-047-10）。
    pub fn connect(self: &Arc<Self>, peer: &str) -> Session {
        let (tools, watching) = watch::channel(false);
        let mut state = self.lock();
        state.last_connection += 1;
        let id = state.last_connection;
        state.connections.insert(id, Connection { peer: peer.to_string(), tools });
        let hint = if state.closed { String::new() } else { format!(" Type \"allow {id}\" to let it ask to use tools.") };
        (self.print)(&format!("[#{id}] {peer} connected. Tools are off.{hint}"));
        drop(state);
        Session { console: Arc::clone(self), id, tools: watching }
    }

    /// 處理終端機的一行輸入。
    pub fn input(&self, line: &str) {
        match command::parse(line) {
            Ok(None) => {}
            Ok(Some(command)) => self.run(command),
            Err(message) => (self.print)(&message),
        }
    }

    /// 終端機的輸入結束：關閉所有連線的工具，等待中的請求一律拒絕。
    pub fn close(&self) {
        let mut state = self.lock();
        state.closed = true;
        let ids: Vec<u64> = state.connections.keys().copied().collect();
        for id in ids {
            turn_off(&mut state, id);
        }
        (self.print)("Input closed. Tools are off for every connection, and nobody can turn them on until the server restarts.");
    }

    fn run(&self, command: Command) {
        let mut state = self.lock();
        let reply = match command {
            Command::Help => command::HELP.to_string(),
            Command::List => list(&state),
            Command::Allow(id) => match state.connections.get(&id) {
                Some(connection) => {
                    connection.tools.send_replace(true);
                    format!("[#{id}] {} can ask to use tools, starting with its next message. You approve each call. Type \"stop {id}\" to turn tools off.", connection.peer)
                }
                None => no_connection(id),
            },
            Command::Stop(id) if state.connections.contains_key(&id) => {
                let refused = turn_off(&mut state, id);
                let waiting = if refused == 0 { String::new() } else { format!(" Refused {refused} waiting request(s).") };
                format!("[#{id}] Tools are off.{waiting}")
            }
            Command::Stop(id) => no_connection(id),
            Command::Yes(id) => answer(&mut state, id, Outcome::Approved),
            Command::No(id) => answer(&mut state, id, Outcome::Refused),
        };
        (self.print)(&reply);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// 關閉一條連線的工具並拒絕它等待中的請求；回傳拒絕了幾個。
fn turn_off(state: &mut State, id: u64) -> usize {
    if let Some(connection) = state.connections.get(&id) {
        connection.tools.send_replace(false);
    }
    let waiting: Vec<u64> = state.requests.iter().filter(|(_, r)| r.connection == id).map(|(n, _)| *n).collect();
    for number in &waiting {
        if let Some(request) = state.requests.remove(number) {
            let _ = request.answer.send(Outcome::ToolsOff);
        }
    }
    waiting.len()
}

fn answer(state: &mut State, number: u64, outcome: Outcome) -> String {
    let Some(request) = state.requests.remove(&number) else {
        return format!("Request {number} is not waiting for an answer. Type \"list\" to see what is.");
    };
    // 送不出去表示回合已經中止，工具不會執行。
    if request.answer.send(outcome).is_err() {
        return format!("Request {number} was already cancelled; nothing ran.");
    }
    let done = if outcome == Outcome::Approved { "approved" } else { "refused" };
    format!("Request {number} {done}.")
}

fn list(state: &State) -> String {
    let mut lines: Vec<String> = state
        .connections
        .iter()
        .map(|(id, c)| format!("[#{id}] {} (tools {})", c.peer, if *c.tools.borrow() { "on" } else { "off" }))
        .collect();
    if lines.is_empty() {
        lines.push("No connections.".to_string());
    }
    lines.extend(state.requests.iter().map(|(n, r)| format!("Request {n} from [#{}]: {} is waiting for your answer.", r.connection, r.tool)));
    lines.join("\n")
}

fn no_connection(id: u64) -> String {
    format!("There is no connection #{id}. Type \"list\" to see connections.")
}

/// 一條連線在控制台的登記；結束時移除，之後不能再開放或核准。
pub struct Session {
    console: Arc<Console>,
    id: u64,
    tools: watch::Receiver<bool>,
}

impl Session {
    /// 本機使用者目前是否開放工具。
    pub fn allowed(&self) -> bool {
        *self.tools.borrow()
    }

    /// 等到工具關閉；已經關閉時立刻返回。
    pub async fn turned_off(&self) {
        // 傳送端只在連線登記移除時消失，視同關閉。
        let _ = self.tools.clone().wait_for(|on| !on).await;
    }

    /// 開新對話：回到預設的關閉狀態（FR-047-10）。
    pub fn new_conversation(&self) {
        if self.allowed() {
            let mut state = self.console.lock();
            turn_off(&mut state, self.id);
            (self.console.print)(&format!("[#{0}] started a new conversation. Tools are off. Type \"allow {0}\" to turn them on again.", self.id));
        }
    }

    /// 在終端機顯示 `shown` 並等候回答。`message` 是遠端的訊息，`shown` 必須已過濾控制字元。
    /// 等待期間丟棄這個 future（斷線、接管、中止）等於取消請求，之後的回答不再有效。
    pub async fn ask(&self, tool: &str, message: &str, shown: &str) -> Outcome {
        let (sender, receiver) = oneshot::channel();
        let number = {
            let mut state = self.console.lock();
            if state.closed || !self.allowed() {
                return Outcome::ToolsOff;
            }
            state.last_request += 1;
            let number = state.last_request;
            let peer = state.connections.get(&self.id).map(|c| c.peer.clone()).unwrap_or_default();
            state.requests.insert(number, Request { connection: self.id, tool: tool.to_string(), answer: sender });
            let said = oh_my_moda_agent::prompt_text::prompt_line("    message: ", message);
            (self.console.print)(&format!(
                "\nRequest {number} from [#{}] {peer}\n{said}\n{}\nType \"y {number}\" to run it once or \"n {number}\" to refuse.",
                self.id,
                shown.trim_matches('\n'),
            ));
            number
        };
        let waiting = Waiting { console: &self.console, number };
        let outcome = match tokio::time::timeout(self.console.answer_within, receiver).await {
            Ok(answer) => answer.unwrap_or(Outcome::ToolsOff),
            Err(_) => {
                waiting.withdraw("nobody answered in time; it did not run");
                Outcome::TimedOut
            }
        };
        drop(waiting);
        outcome
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let mut state = self.console.lock();
        turn_off(&mut state, self.id);
        if let Some(connection) = state.connections.remove(&self.id) {
            (self.console.print)(&format!("[#{}] {} disconnected.", self.id, connection.peer));
        }
    }
}

/// 等待中的請求；丟棄時撤回，因此中止的回合不會留下可核准的請求。
struct Waiting<'a> {
    console: &'a Console,
    number: u64,
}

impl Waiting<'_> {
    fn withdraw(&self, why: &str) {
        let mut state = self.console.lock();
        if state.requests.remove(&self.number).is_some() {
            (self.console.print)(&format!("Request {} cancelled: {why}.", self.number));
        }
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        self.withdraw("the remote session stopped waiting; it did not run");
    }
}

#[cfg(test)]
mod tests;
