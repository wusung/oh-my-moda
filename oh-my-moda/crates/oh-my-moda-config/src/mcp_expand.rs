//! MCP 設定的 `${VAR}`、`${VAR:-default}` 展開（REQ-299，D-151）。
//!
//! 設定原文與展開結果是不同的型別：
//! - [`RawServer`]：設定檔的寫法，用於顯示、寫檔與核准。
//! - [`ExpandedServer`]：展開後的值，只用於連線、健康檢查、`mcp login` 與政策比對。
//!   不能序列化，`Debug` 不印出值。
//!
//! 展開只在本模組進行，不執行指令、不讀檔、不連網。

mod credential_names;
mod redact;
mod syntax;
mod vars;

pub use redact::Redactor;
pub use syntax::without_defaults;
pub(crate) use vars::LaunchEnv;
pub use vars::{server_vars, VarSource};

use crate::mcp_transport::McpTransport;
use credential_names::{is_credential, is_endpoint};
use std::collections::{BTreeMap, BTreeSet};
use syntax::{parse, Segment};

/// 欄位的種類，決定憑證類變數能不能展開。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    /// `command`、`args`、`env`：憑證類變數照常展開（FR-299-04）。
    Stdio,
    /// `url`、`headers`：會送到另一台主機，憑證類變數一律為空（FR-299-05）。
    Remote,
}

/// 展開過程的紀錄；只有變數名稱可以輸出。
#[derive(Clone, Default, PartialEq, Eq)]
struct Notes {
    redactor: Redactor,
    missing: BTreeSet<String>,
    blanked: BTreeSet<String>,
}

/// 展開 `s`；政策的規則端使用，不留紀錄。
pub(crate) fn expand(s: &str, field: Field, vars: &dyn VarSource) -> String {
    expand_noting(s, field, vars, &mut Notes::default())
}

/// 展開結果的一段。
pub(crate) struct Piece {
    pub(crate) text: String,
    /// 值來自環境時為變數名稱；規則中的文字與 `:-` 預設值為 None。
    pub(crate) env_name: Option<String>,
}

/// 分段展開 `s`；不補其他設定檔的值。變數沒有值也沒有預設值時，錯誤為變數名稱。
/// MCP 白名單使用（REQ-295 FR-295-06）。
pub(crate) fn expand_pieces(s: &str, vars: &dyn VarSource) -> Result<Vec<Piece>, String> {
    let literal = |text: &str| Piece { text: text.to_string(), env_name: None };
    let one = |segment| match segment {
        Segment::Text(text) => Ok(literal(text)),
        Segment::Var(var) => match vars.get(var.name) {
            Some(text) => Ok(Piece { text, env_name: Some(var.name.to_string()) }),
            None => var.default.map(literal).ok_or_else(|| var.name.to_string()),
        },
    };
    parse(s).into_iter().map(one).collect()
}

fn expand_noting(s: &str, field: Field, vars: &dyn VarSource, notes: &mut Notes) -> String {
    let mut out = String::new();
    for segment in parse(s) {
        let var = match segment {
            Segment::Text(text) => {
                out.push_str(text);
                continue;
            }
            Segment::Var(var) => var,
        };
        let set = vars.get(var.name);
        if field == Field::Remote && withheld(var.name, set.as_deref()) {
            notes.blanked.insert(var.name.to_string());
            continue;
        }
        let value = set.or_else(|| var.default.map(str::to_string)).or_else(|| vars.fallback(var.name));
        match value {
            Some(value) => {
                if !vars.is_public(var.name) {
                    notes.redactor.add(&value, var.name);
                }
                out.push_str(&value);
            }
            None => {
                notes.missing.insert(var.name.to_string());
                out.push_str(var.raw);
            }
        }
    }
    out
}

/// 變數是否不得送往遠端：憑證類，或值內含帳號密碼的端點。
fn withheld(name: &str, value: Option<&str>) -> bool {
    is_credential(name) || (is_endpoint(name) && value.is_some_and(has_userinfo))
}

fn has_userinfo(url: &str) -> bool {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    authority.contains('@') || url::Url::parse(url).is_ok_and(|u| !u.username().is_empty() || u.password().is_some())
}

/// 一個伺服器的設定原文。
#[derive(Debug, Clone, Copy)]
pub struct RawServer<'a> {
    /// 設定的 `type`；沒有時為空字串。
    pub kind: &'a str,
    pub command: Option<&'a str>,
    pub args: &'a [String],
    pub env: &'a BTreeMap<String, String>,
    pub url: Option<&'a str>,
    pub headers: &'a BTreeMap<String, String>,
}

/// 設定引用的一個變數（核准畫面用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarUse {
    pub name: String,
    /// 憑證類（FR-299-05 的清單）。
    pub credential: bool,
    /// 用在 `command`、`args` 或 `env`。
    pub in_stdio: bool,
    /// 用在 `url` 或 `headers`。
    pub in_remote: bool,
}

impl<'a> RawServer<'a> {
    pub fn transport(&self) -> McpTransport {
        McpTransport::resolve(self.kind, self.command.is_some())
    }

    /// 展開所有欄位；`env` 的鍵名與標頭名稱保留原文。
    pub fn expand(&self, vars: &dyn VarSource) -> ExpandedServer {
        let mut notes = Notes::default();
        let mut one = |s: &str, field| expand_noting(s, field, vars, &mut notes);
        ExpandedServer {
            transport: self.transport(),
            command: self.command.map(|s| one(s, Field::Stdio)),
            args: self.args.iter().map(|s| one(s, Field::Stdio)).collect(),
            env: self.env.iter().map(|(k, s)| (k.clone(), one(s, Field::Stdio))).collect(),
            url: self.url.map(|s| one(s, Field::Remote)),
            headers: self.headers.iter().map(|(k, s)| (k.clone(), one(s, Field::Remote))).collect(),
            notes,
        }
    }

    /// 引用的變數，依出現順序，不重複。
    pub fn references(&self) -> Vec<VarUse> {
        let stdio = self.command.into_iter().chain(self.args.iter().map(String::as_str)).chain(self.env.values().map(String::as_str));
        let remote = self.url.into_iter().chain(self.headers.values().map(String::as_str));
        let mut uses: Vec<VarUse> = Vec::new();
        for (text, field) in stdio.map(|s| (s, Field::Stdio)).chain(remote.map(|s| (s, Field::Remote))) {
            for segment in parse(text) {
                let Segment::Var(var) = segment else { continue };
                let at = uses.iter().position(|u| u.name == var.name).unwrap_or_else(|| {
                    let (name, credential) = (var.name.to_string(), is_credential(var.name));
                    uses.push(VarUse { name, credential, in_stdio: false, in_remote: false });
                    uses.len() - 1
                });
                uses[at].in_stdio |= field == Field::Stdio;
                uses[at].in_remote |= field == Field::Remote;
            }
        }
        uses
    }
}

/// 一個伺服器展開後的值，可能含金鑰：不得顯示、記錄或寫檔。
#[derive(Clone, PartialEq, Eq)]
pub struct ExpandedServer {
    transport: McpTransport,
    command: Option<String>,
    args: Vec<String>,
    env: BTreeMap<String, String>,
    url: Option<String>,
    headers: BTreeMap<String, String>,
    notes: Notes,
}

impl std::fmt::Debug for ExpandedServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = f.debug_struct("ExpandedServer");
        out.field("missing", &self.notes.missing).field("blanked", &self.notes.blanked).finish_non_exhaustive()
    }
}

impl ExpandedServer {
    pub fn transport(&self) -> &McpTransport {
        &self.transport
    }

    /// 要啟動的命令；類型不是 stdio 時為 None，即使設定裡有 `command`（D-207）。
    pub fn command(&self) -> Option<&str> {
        self.command.as_deref().filter(|_| self.transport == McpTransport::Stdio)
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub fn env(&self) -> &BTreeMap<String, String> {
        &self.env
    }

    /// 設定沒有給這個變數時補上。
    pub(crate) fn default_env(&mut self, name: &str, value: &str) {
        self.env.entry(name.to_string()).or_insert_with(|| value.to_string());
    }

    /// 要連線的網址；類型不是遠端時為 None，即使設定裡有 `url`（D-207）。
    pub fn url(&self) -> Option<&str> {
        self.url.as_deref().filter(|_| self.transport.is_remote())
    }

    /// 設定裡的 `url`，不論會不會使用；只供 `serverUrl` 規則比對。
    pub(crate) fn configured_url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn headers(&self) -> &BTreeMap<String, String> {
        &self.headers
    }

    /// 會執行的 `command` 加上 `args`；不啟動命令的伺服器為空。
    pub fn command_line(&self) -> Vec<&str> {
        let Some(command) = self.command() else { return Vec::new() };
        std::iter::once(command).chain(self.args.iter().map(String::as_str)).collect()
    }

    /// 把文字中的代入值換回 `${VAR}`。
    pub fn redactor(&self) -> &Redactor {
        &self.notes.redactor
    }

    /// 缺少變數的警告（FR-299-09）；沒有缺少時為 None。`origin` 是設定檔位置。
    pub fn missing_warning(&self, name: &str, origin: &str) -> Option<String> {
        if self.notes.missing.is_empty() {
            return None;
        }
        let missing = join(&self.notes.missing);
        Some(format!("MCP 伺服器 '{}'（{origin}）Missing environment variables: {missing}", name.escape_debug()))
    }

    /// 把缺少的變數與沒有送出的憑證類變數寫進 debug log；只寫名稱。
    pub fn log_notes(&self, name: &str, origin: &str) {
        if let Some(warning) = self.missing_warning(name, origin) {
            crate::debug::log("mcp", warning);
        }
        if !self.notes.blanked.is_empty() {
            crate::debug::log_with("mcp", || {
                let names = join(&self.notes.blanked);
                format!("MCP server {name:?} ({origin}): credential variables read as empty in url/headers: {names}")
            });
        }
    }
}

fn join(names: &BTreeSet<String>) -> String {
    names.iter().map(String::as_str).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests;
