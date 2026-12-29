//! D-186：端點錯誤、模型名稱、技能說明與路徑中的終端控制字元不得原樣送到終端；導向檔案時位元組不變。
//!
//! 每個檢查都先確認文字有顯示，否則「沒有控制字元」可能只是沒有印出來。
#![cfg(target_os = "linux")]

use crate::d181_terminal_text::{read_request, start_stub, text, Sandbox, Tui};
use serde_json::json;
use std::io::Write;
use std::net::TcpListener;
use std::process::Command;

/// 設定標題、寫入剪貼簿、清除畫面、C1 CSI，夾著一般文字。
const ATTACK: &str = "AB\x1b]0;D186\x07C\x1b]52;c;RDE4Ng==\x07D\x1b[2JE\u{9b}2JF中文✅";
/// `ATTACK` 在終端上應有的樣子。
const SHOWN: &str = "ABCDEF中文✅";
const CLEAR_SCREEN: &str = "\x1b[2J\x1b[1;1H";

/// 對每個請求都回覆相同狀態與內容的端點。
fn endpoint(status: &'static str, body: String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            if read_request(&mut stream).is_some() {
                let len = body.len();
                let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}");
            }
        }
    });
    port
}

fn failing() -> u16 {
    endpoint("400 Bad Request", ATTACK.to_string())
}

fn with_models() -> u16 {
    endpoint("200 OK", json!({"data": [{"id": ATTACK}]}).to_string())
}

/// 過濾後的文字有顯示，而且攻擊文字的任何一段都沒有送到終端。
#[track_caller]
fn assert_filtered(tui: &Tui, what: &str) {
    tui.wait_for(SHOWN);
    let raw = tui.raw();
    for sequence in ["\x1b]0;D186", "RDE4Ng==", "D\x1b[2J", "\u{9b}"] {
        assert!(!raw.contains(sequence), "{what}：{sequence:?} 送到終端：{raw:?}");
    }
}

fn interactive(sb: &Sandbox, port: u16) -> Tui {
    let tui = sb.tui(port, &["--interactive"]);
    tui.wait_for("❯ ");
    tui
}

#[test]
fn d186_endpoint_errors() {
    let port = failing();
    for args in [&["-p", "go"][..], &["--list-models"], &["--model", "nope", "-p", "go"]] {
        let sb = Sandbox::new();
        assert_filtered(&sb.tui(port, args), &format!("{args:?}"));
        let stderr = String::from_utf8(sb.piped(port, args).stderr).unwrap();
        assert!(stderr.contains(ATTACK), "{args:?}：{stderr:?}");
    }
    let sb = Sandbox::new();
    let mut tui = interactive(&sb, port);
    tui.send("/model\r");
    assert_filtered(&tui, "/model");
}

#[test]
fn d186_model_names() {
    let port = with_models();
    let sb = Sandbox::new();
    assert_filtered(&sb.tui(port, &["--list-models"]), "--list-models");
    assert_eq!(String::from_utf8(sb.piped(port, &["--list-models"]).stdout).unwrap(), format!("{ATTACK}\n"));

    let args = ["--model", "nope", "-p", "go"];
    assert_filtered(&sb.tui(port, &args), "--model");
    let stderr = String::from_utf8(sb.piped(port, &args).stderr).unwrap();
    assert!(stderr.contains(ATTACK), "{stderr:?}");

    for command in ["/model\r", "/model nope\r"] {
        let mut tui = interactive(&sb, port);
        tui.send(command);
        assert_filtered(&tui, command);
    }
}

/// 沒有設定模型時列出端點的模型。
#[test]
fn d186_model_names_when_no_model_is_set() {
    let port = with_models();
    let sb = Sandbox::new();
    let unset = |args: &[&str]| -> Command {
        let mut cmd = sb.cmd(&sb.path("proj"), port, args);
        cmd.env_remove("OMMD_MODEL");
        cmd
    };
    assert_filtered(&Tui::spawn(unset(&["-p", "go"])), "-p");
    let mut tui = Tui::spawn(unset(&["--interactive"]));
    tui.wait_for("❯ ");
    tui.send("go\r");
    assert_filtered(&tui, "--interactive");
}

/// 斜線命令的輸出：技能內文與說明來自外部檔案。
#[test]
fn d186_slash_command_output() {
    let sb = Sandbox::new();
    let skill = sb.path("home/.claude/skills/probe");
    std::fs::create_dir_all(&skill).unwrap();
    let escaped = ATTACK.replace('\x1b', "\\x1b").replace('\x07', "\\x07").replace('\u{9b}', "\\u009b");
    std::fs::write(skill.join("SKILL.md"), format!("---\nname: probe\ndescription: \"{escaped}\"\n---\nBODY\n")).unwrap();
    let settings = json!({"skills": {"paths": [sb.path("home/.claude/skills")]}});
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), settings.to_string()).unwrap();
    let (_bodies, port) = start_stub(vec![]);
    let mut tui = interactive(&sb, port);
    tui.send("/skill available\r");
    assert_filtered(&tui, "/skill available");
}

/// 對照：ommd 自己的清除畫面與顏色仍要送出。
#[test]
fn d186_own_sequences_are_kept() {
    let (_bodies, port) = start_stub(vec![]);
    let sb = Sandbox::new();
    let mut tui = interactive(&sb, port);
    tui.send("/context\r");
    tui.wait_for("\x1b[1m /context");
    let cleared = |tui: &Tui| tui.raw().matches(CLEAR_SCREEN).count();
    let before = cleared(&tui);
    tui.send("/clear\r");
    let start = std::time::Instant::now();
    while cleared(&tui) == before {
        assert!(start.elapsed().as_secs() < 30, "/clear 沒有清除畫面：{:?}", tui.raw());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// `/copy` 的預設寫檔路徑以看得見的寫法顯示；檔案寫到真正的路徑。
#[test]
fn d186_copy_path() {
    let sb = Sandbox::new();
    let dir = sb.path("p\x1b]0;D186\x07\u{9b}2J");
    std::fs::create_dir(&dir).unwrap();
    let answer = "OMSG\n```\ncode\n```\nEND1";
    let (_bodies, port) = start_stub(vec![text(answer)]);
    let mut tui = Tui::spawn(sb.cmd(&dir, port, &["--interactive"]));
    tui.wait_for("❯ ");
    tui.send("go\r");
    tui.wait_for("END1");
    tui.send("/copy\r");
    tui.wait_for("輸入編號後");
    tui.send("w\r");
    let visible = r"/p\x1b]0;D186\x07\x9b2J/ommd-copy-1.md";
    let asked = tui.between("使用預設 ", "；Esc 取消）： ");
    assert!(asked.ends_with(visible), "{asked:?}");
    tui.send("\r");
    let done = tui.between("寫入檔案：", "ommd-copy-1.md\r\n") + "ommd-copy-1.md";
    assert!(done.ends_with(visible), "{done:?}");
    assert_eq!(std::fs::read_to_string(dir.join("ommd-copy-1.md")).unwrap(), answer);
}

#[test]
fn d186_critique() {
    let (_bodies, port) = start_stub(vec![text(ATTACK), text(ATTACK)]);
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), r#"{"autoMode":{"allow":["run tests"]}}"#).unwrap();
    assert_filtered(&sb.tui(port, &["auto-mode", "critique"]), "critique");
    let out = sb.piped(port, &["auto-mode", "critique"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{ATTACK}\n"));
}
