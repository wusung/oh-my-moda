//! SA-366（REQ-324）：互動模式 `/login`、`/logout` 支援 ChatGPT。
//!
//! 執行檔的端點固定是 OpenAI，沒有開關可改。這裡的測試不可走到換取或撤銷 token 的步驟：
//! 不送出 `state` 正確又有授權碼的回呼，也不登出有 token 的帳號。
#![cfg(target_os = "linux")]

use crate::d217_support::{BAR, CTRL_C, STEP, Sandbox, Tui};
use crate::d217_support::stub::{Reply, Stub, text};
use crate::sa366_auth_chatgpt::{save, saved, TOKEN, EMAIL, DENIED, WRONG_STATE};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::time::Duration;

const SIZE: (u16, u16) = (120, 40);

fn ommd(sb: &Sandbox, port: u16, args: &[&str]) -> Command {
    sb.command(port, args)
}

fn url_in(text: &str) -> String {
    text.lines().map(str::trim).find(|line| line.starts_with("https://")).expect(text).to_string()
}

fn param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let query = url.split_once('?')?.1;
    query.split('&').find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

/// 對回呼連接埠送出 query，讀回應。
fn callback(port: u16, query: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(STEP)).unwrap();
    write!(stream, "GET /auth/callback?{query} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.starts_with("HTTP/1.1 400 "), "{reply}");
    reply
}

fn model_replies() -> Vec<Reply> {
    vec![
        Reply::Json(vec![text("回覆一")]),
        Reply::Json(vec![text("回覆二")]),
    ]
}

/// 啟動互動 ommd（綁定 stub 連接埠），等輸出提示列，回傳 (tui, stub, port)。
fn start_tui(sb: &Sandbox, replies: Vec<Reply>) -> (Tui, Stub, u16) {
    let (stub, port) = Stub::start(replies);
    let tui = Tui::spawn(ommd(sb, port, &["--interactive"]), SIZE);
    tui.wait_count("❯ ", 1);
    (tui, stub, port)
}

/// 送一則暖身訊息，等回覆。
fn warm_up(tui: &mut Tui) {
    tui.send("hi\r");
    tui.wait_count("回覆一", 1);
}

/// 寫入一個沒有帳號的 ChatGPT 帳號檔，讓 `saved()` 不會因檔不存在而 panic。
fn empty_accounts(sb: &Sandbox) {
    let file = json!({
        "version": 1,
        "host_id": "urn:uuid:00000000-0000-4000-8000-000000000000",
        "active": [],
        "accounts": []
    });
    std::fs::write(sb.path("home/.ommd/.chatgpt.json"), file.to_string()).unwrap();
}

#[test]
fn the_list_offers_chatgpt_and_a_refusal_keeps_the_session() {
    let sb = Sandbox::new();
    empty_accounts(&sb);
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);

    tui.send("/login\r");
    tui.wait_count("Continue with ChatGPT", 1);
    tui.send("2\r");
    let url = url_in(&tui.raw());
    assert!(url.starts_with("https://"), "{}", tui.raw());
    let cb_port = port(&url);
    let state = param(&url, "state").unwrap();

    // 回呼 state 正確但 error=access_denied → 登入失敗
    let reply = callback(cb_port, &format!("error=access_denied&state={state}"));
    assert!(reply.starts_with("HTTP/1.1 400 "), "{}", reply);
    tui.wait_count("登入失敗：", 1);
    tui.wait_count(DENIED, 1);

    // 會話可繼續
    tui.send("hi again\r");
    tui.wait_count("回覆二", 1);

    // 帳號檔的 accounts 是空的
    assert_eq!(saved(&sb)["accounts"], json!([]));
}

#[test]
fn ctrl_c_cancels_and_keeps_the_session() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);

    // 第一次：選單出現時 Ctrl+C
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);
    tui.send("/login chatgpt\r");
    tui.wait_count("選擇帳號", 1);
    tui.send(CTRL_C);
    tui.wait_count("登入取消", 1);

    // 第二次：選 3（新增帳號），URL 出現後 Ctrl+C
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);
    tui.send("/login chatgpt\r");
    tui.wait_count("選擇帳號", 1);
    tui.send("3\r");
    let url = url_in(&tui.raw());
    let cb_port = port(&url);
    let _state = param(&url, "state").unwrap();
    tui.send(CTRL_C);
    tui.wait_count("登入取消", 1);

    // 會話可以繼續
    tui.send("hi\r");
    tui.wait_count("回覆二", 1);

    assert_eq!(saved(&sb), before);
}

#[test]
fn a_pasted_url_is_checked_and_not_shown() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true)]);
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);
    tui.send("/login chatgpt\r");
    tui.wait_count("選擇帳號", 1);
    tui.send("\r"); // 空白＝使用中的帳號
    tui.wait_count("回呼網址：", 1);
    let url = url_in(&tui.raw());
    let cb_port = port(&url);

    // 貼上錯誤 state 的回呼網址
    tui.send(&format!("http://127.0.0.1:{cb_port}/auth/callback?code=FAKE-CODE-366&state=wrong\r"));
    tui.wait_count(WRONG_STATE, 1);
    assert!(!tui.raw().contains("FAKE-CODE-366"), "{}", tui.raw());

    // 會話可以繼續
    tui.send("hi\r");
    tui.wait_count("回覆二", 1);
}

#[test]
fn choosing_another_account_switches_in_the_session() {
    let sb = Sandbox::new();
    save(&sb, &[("a", true), ("b", true)]);
    let before = saved(&sb);
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);
    tui.send("/login chatgpt\r");
    tui.wait_count("選擇帳號", 1);
    tui.send("2\r");
    tui.wait_count("已切換到 ChatGPT 帳號", 1);

    let after = saved(&sb);
    assert_eq!(after["active"], json!(["client-b", "b"]));
    assert_eq!(after["accounts"], before["accounts"]);
    assert!(!tui.raw().contains(TOKEN), "{}", tui.raw());
    assert!(!tui.raw().contains("https://"), "{}", tui.raw());
}

#[test]
fn logout_covers_both_stores() {
    let sb = Sandbox::new();
    save(&sb, &[("a", false)]);
    // 寫一把假 moda 金鑰到憑證庫
    let mut login = ommd(&sb, 9, &["auth", "login", "--provider", "moda"]).stdin(Stdio::piped()).spawn().unwrap();
    login.stdin.take().unwrap().write_all(b"sk-fake-sa366-0123456789\n").unwrap();
    assert!(login.wait().unwrap().success());
    let credentials = || std::fs::read_to_string(sb.path("home/.ommd/.credentials.json")).unwrap_or_default();
    assert!(credentials().contains("sk-fake-sa366"));

    // /logout chatgpt → 已是登出狀態，moda 金鑰還在
    let (mut tui, _stub, _port) = start_tui(&sb, model_replies());
    warm_up(&mut tui);
    tui.send("/logout chatgpt\r");
    tui.wait_count("已是登出狀態", 1);
    assert!(credentials().contains("sk-fake-sa366"));

    // /logout → 已登出全部提供者，moda 金鑰消失
    tui.send("/logout\r");
    tui.wait_count("已登出全部提供者", 1);
    assert!(!credentials().contains("sk-fake-sa366"));

    // 帳號檔壞掉的沙盒：/logout → 有 已登出全部提供者 與 ChatGPT 登出失敗，會話可繼續
    let sb2 = Sandbox::new();
    std::fs::write(sb2.path("home/.ommd/.chatgpt.json"), "{").unwrap();
    let (mut tui2, _stub2, _port2) = start_tui(&sb2, model_replies());
    warm_up(&mut tui2);
    tui2.send("/logout\r");
    tui2.wait_count("已登出全部提供者", 1);
    tui2.wait_count("ChatGPT 登出失敗", 1);
    tui2.send("hi\r");
    tui2.wait_count("回覆二", 1);
}

#[test]
fn auth_login_offers_the_same_list() {
    // 沒有不支援旗標：選 2 → 印出網址；Ctrl+C → 結束碼 130
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(model_replies());
    let mut cmd = ommd(&sb, port, &["auth", "login"]);
    let mut tui = Tui::spawn(cmd, SIZE);
    tui.wait_count("Continue with ChatGPT", 1);
    tui.send("2\r");
    let url = url_in(&tui.raw());
    assert!(url.starts_with("https://"), "{}", tui.raw());
    tui.send(CTRL_C);
    tui.wait_exit();
    assert_eq!(tui.child.wait().unwrap().code(), Some(130));
    drop(stub);

    // 加 --sso：選 2 → 結束碼 1，沒有網址（防止第 1 點回歸）
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(model_replies());
    let mut cmd = ommd(&sb, port, &["auth", "login", "--sso"]);
    let mut tui = Tui::spawn(cmd, SIZE);
    tui.wait_count("Continue with ChatGPT", 1);
    tui.send("2\r");
    tui.wait_exit();
    assert_eq!(tui.child.wait().unwrap().code(), Some(1));
    assert!(!tui.raw().contains("https://"), "{}", tui.raw());
    // stdin 是管線時，不得把金鑰當成 chatgpt 憑證寫入
    assert!(!sb.path("home/.ommd/.chatgpt.json").exists());
    assert!(!sb.path("home/.ommd/.credentials.json").exists());
    drop(stub);

    // 管線送金鑰並加 --method device → 結束碼 1，stderr 含 不支援 --method，檔案不含金鑰
    let sb = Sandbox::new();
    let mut cmd = ommd(&sb, 9, &["auth", "login", "--provider", "chatgpt", "--method", "device"]);
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"FAKE-KEY-366\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", String::from_utf8_lossy(&output.stderr));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("不支援 --method"), "{}", stderr);
    let home = sb.path("home");
    let files: Vec<std::path::PathBuf> = std::fs::read_dir(home)
        .unwrap()
        .flat_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    for f in &files {
        let content = std::fs::read_to_string(f).unwrap_or_default();
        assert!(!content.contains("FAKE-KEY-366"), "{f:?} 應不含金鑰");
    }
}
