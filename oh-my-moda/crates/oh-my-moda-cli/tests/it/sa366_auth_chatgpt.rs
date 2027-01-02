//! SA-366（REQ-324）：`auth login --provider chatgpt`，以及 `auth status`、`auth logout` 的 ChatGPT 部分。
//!
//! 執行檔的端點固定是 OpenAI，沒有開關可改。這裡的測試不可走到換取或撤銷 token 的步驟：
//! 不送出 `state` 正確又有授權碼的回呼，也不登出有 token 的帳號。
#![cfg(target_os = "linux")]

use crate::d217_support::{BAR, CTRL_C, STEP, Sandbox, Tui};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, ChildStderr, Command, Output, Stdio};
use std::time::{Duration, Instant};

const LOGIN: [&str; 4] = ["auth", "login", "--provider", "chatgpt"];
pub(crate) const TOKEN: &str = "FAKE-CHATGPT-TOKEN";
pub(crate) const EMAIL: &str = "same@example.test";
pub(crate) const DENIED: &str = "使用者拒絕了 ChatGPT 授權";
pub(crate) const WRONG_STATE: &str = "授權回呼的 state 不正確";

fn ommd(sb: &Sandbox, args: &[&str]) -> Command {
    sb.command(9, args)
}

/// 寫入帳號檔。每個帳號是（subject, 是否有 token），第一個是使用中的帳號。
pub(crate) fn save(sb: &Sandbox, accounts: &[(&str, bool)]) {
    let account = |(subject, signed_in): &(&str, bool)| {
        let tokens = json!({"access_token": TOKEN, "refresh_token": TOKEN, "id_token": TOKEN,
            "scopes": [], "expires_at": 4_000_000_000_i64, "earliest_refresh_at": null});
        json!({"client_id": format!("client-{subject}"), "subject": subject, "email": EMAIL,
            "tokens": signed_in.then_some(tokens)})
    };
    let active = accounts[0].0;
    let file = json!({"version": 1, "host_id": "urn:uuid:00000000-0000-4000-8000-000000000000",
        "active": [format!("client-{active}"), active],
        "accounts": accounts.iter().map(account).collect::<Vec<_>>()});
    std::fs::create_dir_all(sb.path("home/.ommd/chatgpt")).unwrap();
    std::fs::write(sb.path("home/.ommd/chatgpt/accounts.json"), file.to_string()).unwrap();
}

pub(crate) fn saved(sb: &Sandbox) -> Value {
    serde_json::from_slice(&std::fs::read(sb.path("home/.ommd/chatgpt/accounts.json")).unwrap()).unwrap()
}

/// stdin 不是終端的登入，已印出授權網址。
struct Login {
    child: Child,
    stderr: BufReader<ChildStderr>,
    text: String,
}

impl Login {
    fn start(mut cmd: Command) -> Self {
        let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let stderr = BufReader::new(child.stderr.take().unwrap());
        let mut login = Self { child, stderr, text: String::new() };
        login.read_until("https://");
        login
    }

    fn read_until(&mut self, needle: &str) {
        while !self.text.contains(needle) {
            let read = self.stderr.read_line(&mut self.text).unwrap();
            assert!(read > 0, "沒有印出 {needle:?}：{}", self.text);
        }
    }

    fn url(&self) -> String {
        url_in(&self.text)
    }

    /// 對回呼送出 `query`，等登入結束，回傳（結束碼, stdout）。
    fn callback(&mut self, query: &str) -> (Option<i32>, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port(&self.url()))).unwrap();
        stream.set_read_timeout(Some(STEP)).unwrap();
        write!(stream, "GET /auth/callback?{query} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 400 "), "{reply}");
        self.stderr.read_to_string(&mut self.text).unwrap();
        let mut stdout = String::new();
        self.child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
        (self.child.wait().unwrap().code(), stdout)
    }

    /// 以「使用者拒絕」結束。
    fn deny(&mut self) {
        let query = format!("error=access_denied&state={}", param(&self.url(), "state").unwrap());
        assert_eq!(self.callback(&query), (Some(1), String::new()), "{}", self.text);
        assert!(self.text.contains(DENIED), "{}", self.text);
    }
}

impl Drop for Login {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn url_in(text: &str) -> String {
    text.lines().map(str::trim).find(|line| line.starts_with("https://")).expect(text).to_string()
}

/// 查詢參數的原始值（未解碼）。
pub(crate) fn param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let query = url.split_once('?')?.1;
    query.split('&').find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

/// `redirect_uri` 的連接埠。
pub(crate) fn port(url: &str) -> u16 {
    let redirect = param(url, "redirect_uri").unwrap();
    let rest = redirect.strip_prefix("http%3A%2F%2F127.0.0.1%3A").expect(redirect);
    rest.split('%').next().unwrap().parse().unwrap()
}

fn run(sb: &Sandbox, args: &[&str]) -> (Option<i32>, String, String) {
    let Output { status, stdout, stderr } = ommd(sb, args).stdin(Stdio::null()).output().unwrap();
    (status.code(), String::from_utf8(stdout).unwrap(), String::from_utf8(stderr).unwrap())
}

#[test]
fn without_a_browser_it_prints_both_ways() {
    let sb = Sandbox::new();
    let mut login = Login::start(ommd(&sb, &LOGIN));
    let url = login.url();
    let port = port(&url);
    login.read_until(&format!("ssh -L {port}:127.0.0.1:{port} "));
    assert_eq!(param(&url, "client_id"), Some("dynamic_agent_client"));
    assert_eq!(param(&url, "agent_name_hint"), Some("ommd"));
    login.deny();
    // stdin 不是終端，不能貼上。
    assert!(!login.text.contains("貼在這裡"), "{}", login.text);
    assert_eq!(saved(&sb)["accounts"], json!([]));
}

#[test]
fn a_callback_with_a_wrong_state_is_refused() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);
    let mut login = Login::start(ommd(&sb, &LOGIN));
    assert_eq!(login.callback("code=FAKE-CODE&state=wrong"), (Some(1), String::new()));
    assert!(login.text.contains(WRONG_STATE), "{}", login.text);
    assert_eq!(saved(&sb), before);
}

#[test]
fn it_opens_the_browser_only_when_there_is_one() {
    for (envs, opens) in [(vec!["DISPLAY"], true), (vec!["DISPLAY", "SSH_CONNECTION"], false)] {
        let sb = Sandbox::new();
        let (bin, opened) = (sb.path("bin"), sb.path("opened"));
        std::fs::create_dir(&bin).unwrap();
        let script = format!("#!/bin/sh\nprintf '%s' \"$1\" > '{0}.tmp' && mv '{0}.tmp' '{0}'\n", opened.display());
        std::fs::write(bin.join("xdg-open"), script).unwrap();
        std::fs::set_permissions(bin.join("xdg-open"), PermissionsExt::from_mode(0o755)).unwrap();
        let path = std::env::var("PATH").unwrap();
        let mut cmd = ommd(&sb, &LOGIN);
        cmd.env("PATH", format!("{}:{path}", bin.display())).envs(envs.iter().map(|name| (name, "x")));
        let mut login = Login::start(cmd);
        if opens {
            let start = Instant::now();
            while !opened.exists() {
                assert!(start.elapsed() < STEP, "沒有開瀏覽器：{}", login.text);
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(std::fs::read_to_string(&opened).unwrap(), login.url());
        } else {
            login.read_until("ssh -L ");
        }
        login.deny();
        assert_eq!((opened.exists(), login.text.contains("ssh -L ")), (opens, !opens), "{envs:?}");
    }
}

#[test]
fn a_returning_account_is_reused() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let mut login = Login::start(ommd(&sb, &LOGIN));
    let url = login.url();
    assert_eq!(param(&url, "client_id"), Some("client-a"));
    assert_eq!(param(&url, "login_hint"), Some("same%40example.test"));
    assert_eq!((param(&url, "agent_name_hint"), param(&url, "id_token_hint")), (None, None));
    login.deny();
    assert!(!login.text.contains(TOKEN), "{}", login.text);
}

#[test]
fn choosing_another_account_switches() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);
    let mut tui = Tui::spawn(ommd(&sb, &LOGIN), BAR);
    tui.wait_count("選擇帳號", 1);
    tui.send("2\n");
    tui.wait_exit();
    tui.wait_count(&format!("已切換到 ChatGPT 帳號 {EMAIL}"), 1);
    assert_eq!(tui.child.wait().unwrap().code(), Some(0));
    assert!(!tui.raw().contains("https://"), "{}", tui.raw());
    let after = saved(&sb);
    assert_eq!(after["active"], json!(["client-b", "b"]));
    assert_eq!(after["accounts"], before["accounts"]);
}

#[test]
fn status_lists_the_accounts() {
    let sb = Sandbox::new();
    let (code, plain, _) = run(&sb, &["auth", "status", "--json"]);
    let mut plain: Value = serde_json::from_str(&plain).unwrap();
    assert_eq!((code, plain.get("chatgptAccounts")), (Some(0), None));
    let (_, plain_text, _) = run(&sb, &["auth", "status", "--text"]);

    save(&sb, &[("a", true), ("b", false)]);
    let (code, listed, _) = run(&sb, &["auth", "status", "--json"]);
    assert!(code == Some(0) && !listed.contains(TOKEN), "{listed}");
    plain["chatgptAccounts"] = json!([
        {"account": EMAIL, "active": true, "signedIn": true},
        {"account": EMAIL, "active": false, "signedIn": false},
    ]);
    assert_eq!(serde_json::from_str::<Value>(&listed).unwrap(), plain);
    let (_, text, _) = run(&sb, &["auth", "status", "--text"]);
    assert_eq!(text, format!("{plain_text}ChatGPT accounts:\n  - {EMAIL} (active)\n  - {EMAIL} (signed out)\n"));

    std::fs::create_dir_all(sb.path("home/.ommd/chatgpt")).unwrap();
    std::fs::write(sb.path("home/.ommd/chatgpt/accounts.json"), format!("{{\"{TOKEN}")).unwrap();
    let (code, text, warning) = run(&sb, &["auth", "status", "--text"]);
    assert_eq!((code, text), (Some(0), plain_text));
    assert!(warning.contains("無法讀取 ChatGPT 帳號") && !warning.contains(TOKEN), "{warning}");
}

#[test]
fn logout_without_tokens_is_quiet() {
    let sb = Sandbox::new();
    save(&sb, &[("a", false)]);
    let before = saved(&sb);
    for args in [vec!["auth", "logout"], vec!["auth", "logout", "--provider", "chatgpt"]] {
        let (code, stdout, stderr) = run(&sb, &args);
        assert!(code == Some(0) && stdout.contains("已是登出狀態"), "{args:?}：{stdout}{stderr}");
        assert!(!stderr.contains("撤銷"), "{stderr}");
        assert_eq!(saved(&sb), before);
    }
}

/// 帳號檔壞掉時，其他憑證照樣清除，但不可說成已全部登出。
#[test]
fn logout_reports_a_broken_account_file() {
    let sb = Sandbox::new();
    let mut login = ommd(&sb, &["auth", "login", "--provider", "moda"]).stdin(Stdio::piped()).spawn().unwrap();
    login.stdin.take().unwrap().write_all(b"sk-fake-sa366-0123456789\n").unwrap();
    assert!(login.wait().unwrap().success());
    let credentials = || std::fs::read_to_string(sb.path("home/.ommd/.credentials.json")).unwrap_or_default();
    assert!(credentials().contains("sk-fake-sa366"));
    std::fs::create_dir_all(sb.path("home/.ommd/chatgpt")).unwrap();
    std::fs::write(sb.path("home/.ommd/chatgpt/accounts.json"), "{").unwrap();
    let (code, _, stderr) = run(&sb, &["auth", "logout"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("ChatGPT 登出失敗"), "{stderr}");
    assert!(!credentials().contains("sk-fake-sa366"));
}

#[test]
fn other_methods_are_refused() {
    let sb = Sandbox::new();
    for extra in [&["--method", "api-key"][..], &["--sso"], &["--console"]] {
        let (code, stdout, stderr) = run(&sb, &[&LOGIN[..], extra].concat());
        assert!(code == Some(1) && stderr.contains("--provider chatgpt 不支援"), "{extra:?}：{stderr}");
        assert!(!format!("{stdout}{stderr}").contains("https://"), "{extra:?}：{stdout}{stderr}");
    }
    assert!(!sb.path("home/.ommd/chatgpt/accounts.json").exists());
}

/// 登入結束後，終端設定要與沒有執行過 ommd 的終端相同。
#[test]
fn ctrl_c_and_a_pasted_url() {
    let modes = Tui::spawn(Command::new("true"), BAR).modes();
    for paste in [true, false] {
        let sb = Sandbox::new();
        save(&sb, &[("a", true)]);
        let before = saved(&sb);
        let mut tui = Tui::spawn(ommd(&sb, &LOGIN), BAR);
        tui.wait_count("選擇帳號", 1);
        tui.send("\n");
        tui.wait_count("回呼網址：", 1);
        // 空白行忽略，再問一次。
        tui.send("\n");
        tui.wait_count("回呼網址：", 2);
        let (code, message) = if paste {
            let port = port(&url_in(&tui.raw()));
            tui.send(&format!("http://127.0.0.1:{port}/auth/callback?code=PASTED-CODE&state=wrong\n"));
            (1, WRONG_STATE)
        } else {
            tui.send(CTRL_C);
            (130, "登入取消（Ctrl-C）")
        };
        tui.wait_exit();
        tui.wait_count(message, 1);
        assert_eq!(tui.child.wait().unwrap().code(), Some(code));
        assert!(!tui.raw().contains("PASTED-CODE"), "{}", tui.raw());
        assert_eq!(tui.modes(), modes);
        assert_eq!(saved(&sb), before);
    }
}
