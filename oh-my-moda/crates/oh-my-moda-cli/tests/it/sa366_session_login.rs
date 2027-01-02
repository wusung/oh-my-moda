//! SA-366（REQ-324）：會話內的 `/login`、`/logout` 與 `ommd auth login` 清單的 ChatGPT 部分。
//!
//! 執行檔的端點固定是 OpenAI，沒有開關可改。這裡的測試不可走到換取或撤銷 token 的步驟：
//! 不送出 `state` 正確又有授權碼的回呼，也不登出有 token 的帳號。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub, text};
use crate::d217_support::{BAR, CTRL_C, STEP, Sandbox, Tui};
use crate::sa366_auth_chatgpt::{DENIED, EMAIL, TOKEN, WRONG_STATE, param, port, save, saved, url_in};
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Stdio;

const LIST: &str = "選擇提供者 [1]: ";
const ACCOUNTS: &str = "選擇帳號（";
const PASTE: &str = "回呼網址：";
const KEY: &str = "sk-fake-sa366-0123456789";

/// 啟動會話並完成第一個回合。
fn session(sb: &Sandbox) -> Tui {
    let reply = |n: usize| Reply::Json(vec![text(&format!("REPLY-{n}"))]);
    let (_, port) = Stub::start(vec![reply(1), reply(2)]);
    let mut tui = Tui::start(sb, port, BAR, &["--prompt-suggestions", "false"]);
    say(&mut tui, 1);
    tui
}

/// 送出第 `n` 則訊息並等到回覆。
fn say(tui: &mut Tui, n: usize) {
    tui.send("hello\r");
    tui.wait_count(&format!("REPLY-{n}"), 1);
}

/// 把一把假 moda 金鑰存進憑證庫。
fn store_key(sb: &Sandbox) {
    let mut login = sb.command(9, &["auth", "login", "--provider", "moda"]).stdin(Stdio::piped()).spawn().unwrap();
    login.stdin.take().unwrap().write_all(format!("{KEY}\n").as_bytes()).unwrap();
    assert!(login.wait().unwrap().success());
    assert!(credentials(sb).contains(KEY));
}

fn credentials(sb: &Sandbox) -> String {
    std::fs::read_to_string(sb.path("home/.ommd/.credentials.json")).unwrap_or_default()
}

#[test]
fn the_list_offers_chatgpt_and_a_refusal_keeps_the_session() {
    let sb = Sandbox::new();
    let mut tui = session(&sb);
    tui.send("/login\r");
    tui.wait_count(LIST, 1);
    assert!(tui.raw().contains("2. Continue with ChatGPT"), "{}", tui.raw());
    tui.send("2\n");
    tui.wait_count(PASTE, 1);
    assert_eq!(tui.count("ssh -L "), 1, "{}", tui.raw());

    let url = url_in(&tui.raw());
    let mut stream = TcpStream::connect(("127.0.0.1", port(&url))).unwrap();
    stream.set_read_timeout(Some(STEP)).unwrap();
    let state = param(&url, "state").unwrap();
    write!(stream, "GET /auth/callback?error=access_denied&state={state} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.starts_with("HTTP/1.1 400 "), "{reply}");

    tui.wait_count(&format!("登入失敗：{DENIED}"), 1);
    say(&mut tui, 2);
    assert_eq!(saved(&sb)["accounts"], json!([]));
}

#[test]
fn ctrl_c_cancels_and_keeps_the_session() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);
    let mut tui = session(&sb);
    // 在帳號選單取消。
    tui.send("/login chatgpt\r");
    tui.wait_count(ACCOUNTS, 1);
    tui.send(CTRL_C);
    tui.wait_count("登入取消（Ctrl-C）", 1);
    assert_eq!(tui.count(PASTE), 0, "{}", tui.raw());
    // 選「新增帳號」，等瀏覽器時取消。
    tui.send("/login chatgpt\r");
    tui.wait_count(ACCOUNTS, 2);
    tui.send("3\n");
    tui.wait_count(PASTE, 1);
    tui.send(CTRL_C);
    tui.wait_count("登入取消（Ctrl-C）", 2);
    say(&mut tui, 2);
    assert_eq!(saved(&sb), before);
}

#[test]
fn a_pasted_url_is_checked_and_not_shown() {
    let sb = Sandbox::new();
    let mut tui = session(&sb);
    tui.send("/login chatgpt\r");
    tui.wait_count(PASTE, 1);
    let port = port(&url_in(&tui.raw()));
    tui.send(&format!("http://127.0.0.1:{port}/auth/callback?code=FAKE-CODE-366&state=wrong\n"));
    tui.wait_count(WRONG_STATE, 1);
    say(&mut tui, 2);
    assert!(!tui.raw().contains("FAKE-CODE-366"), "{}", tui.raw());
}

#[test]
fn choosing_another_account_switches_in_the_session() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);
    let mut tui = session(&sb);
    tui.send("/login chatgpt\r");
    tui.wait_count(ACCOUNTS, 1);
    tui.send("2\n");
    tui.wait_count(&format!("已切換到 ChatGPT 帳號 {EMAIL}"), 1);
    say(&mut tui, 2);
    assert_eq!(tui.count(PASTE), 0, "{}", tui.raw());
    assert!(!tui.raw().contains(TOKEN), "{}", tui.raw());
    let after = saved(&sb);
    assert_eq!(after["active"], json!(["client-b", "b"]));
    assert_eq!(after["accounts"], before["accounts"]);
}

#[test]
fn logout_covers_both_stores() {
    let sb = Sandbox::new();
    save(&sb, &[("a", false)]);
    store_key(&sb);
    let mut tui = session(&sb);
    tui.send("/logout chatgpt\r");
    tui.wait_count("已是登出狀態", 1);
    assert!(credentials(&sb).contains(KEY), "只登出 ChatGPT");
    tui.send("/logout\r");
    tui.wait_count("已登出全部提供者", 1);
    assert!(!credentials(&sb).contains(KEY));
    assert_eq!(tui.count("ChatGPT 登出失敗"), 0, "{}", tui.raw());
}

/// 帳號檔壞掉時，其他憑證照樣清除，兩項結果都要說明。
#[test]
fn logout_reports_a_broken_account_file() {
    let sb = Sandbox::new();
    store_key(&sb);
    std::fs::create_dir_all(sb.path("home/.ommd/chatgpt")).unwrap();
    std::fs::write(sb.path("home/.ommd/chatgpt/accounts.json"), "{").unwrap();
    let mut tui = session(&sb);
    tui.send("/logout\r");
    tui.wait_count("ChatGPT 登出失敗", 1);
    assert_eq!(tui.count("已登出全部提供者"), 1, "{}", tui.raw());
    assert!(!credentials(&sb).contains(KEY));
    say(&mut tui, 2);
}

/// `ommd auth login` 的清單也有 ChatGPT；不支援的旗標在開始登入前拒絕。
#[test]
fn auth_login_offers_the_same_list() {
    for (args, code) in [(&["auth", "login"][..], 130), (&["auth", "login", "--sso"], 1)] {
        let sb = Sandbox::new();
        let mut tui = Tui::spawn(sb.command(9, args), BAR);
        tui.wait_count(LIST, 1);
        tui.send("2\n");
        if code == 130 {
            tui.wait_count(PASTE, 1);
            tui.send(CTRL_C);
        }
        tui.wait_exit();
        assert_eq!(tui.child.wait().unwrap().code(), Some(code), "{}", tui.raw());
        assert_eq!(tui.raw().contains("https://"), code == 130, "{}", tui.raw());
    }
}

/// 從 stdin 傳入的內容不可存成 ChatGPT 的金鑰。
#[test]
fn piped_input_is_not_stored_as_a_key() {
    let sb = Sandbox::new();
    let args = ["auth", "login", "--provider", "chatgpt", "--method", "device"];
    let mut child = sb.command(9, &args).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // 指令不讀 stdin，可能在寫入之前就結束。
    let _ = child.stdin.take().unwrap().write_all(format!("{KEY}\n").as_bytes());
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("不支援 --method"), "{stderr}");
    assert_eq!(credentials(&sb), "");
}
