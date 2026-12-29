//! SA-395 第 2 批：斷線後以對話代號接回原對話（REQ-395 FR-395-02、FR-395-06）。
//! 一律檢查送給模型的請求，不看模型的回答。
#![cfg(unix)]

use crate::d114_support::wait_for;
use crate::sa047_remote_control_reply::{Fixture, KEY, SLOW, WAIT};
use crate::sa395_remote_conversation::{ask, last_request, message, ALPHA};
use oh_my_moda_cli::remote_conversations::greeting::{self, Origin};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

const RESUMED: &str = "已重新連線，接回原對話。";
const LOST: &str = "無法接回原對話，已開新對話。";
const INCOMPLETE: &str = "最後一則訊息的回覆沒有收完；需要時請重新輸入。";

/// 用戶端與伺服器之間的網路；可以只切斷用戶端那一側。
struct Network {
    addr: String,
    /// 每條連線的（用戶端側、伺服器側）。
    links: Arc<Mutex<Vec<(TcpStream, TcpStream)>>>,
    /// 最近轉送給用戶端的資料是否以回覆結束標示結尾。
    reply_ended: Arc<AtomicBool>,
}

impl Network {
    fn to(server: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let (links, server) = (Arc::new(Mutex::new(Vec::new())), server.to_string());
        let accepted = Arc::clone(&links);
        let reply_ended = Arc::new(AtomicBool::new(false));
        let ended = Arc::clone(&reply_ended);
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let Ok(upstream) = TcpStream::connect(&server) else { continue };
                let pair = || (client.try_clone().unwrap(), upstream.try_clone().unwrap());
                accepted.lock().unwrap().push(pair());
                let (mut from, mut to) = pair();
                // 用戶端側中斷時不通知伺服器，與真實的網路中斷相同。
                std::thread::spawn(move || std::io::copy(&mut from, &mut to));
                let (to, from) = pair();
                let ended = Arc::clone(&ended);
                std::thread::spawn(move || forward_replies(from, to, &ended));
            }
        });
        Self { addr, links, reply_ended }
    }

    /// 切斷最近一條連線的用戶端側，回傳仍然連著的伺服器側。
    fn cut_client_side(&self) -> TcpStream {
        let (client, server) = self.links.lock().unwrap().pop().expect("沒有連線");
        client.shutdown(Shutdown::Both).unwrap();
        server
    }

    /// 等目前的回覆完整送達用戶端，再切斷兩側。
    fn cut(&self) {
        wait_for("回覆結束", || self.reply_ended.load(Ordering::SeqCst));
        self.reply_ended.store(false, Ordering::SeqCst);
        self.cut_client_side().shutdown(Shutdown::Both).unwrap();
    }
}

fn forward_replies(mut from: TcpStream, mut to: TcpStream, ended: &AtomicBool) {
    let (mut buf, mut tail) = ([0; 4096], Vec::new());
    while let Ok(n @ 1..) = from.read(&mut buf) {
        ended.store(false, Ordering::SeqCst); // 用戶端先印出文字時，不得看到上一則回覆的狀態
        if to.write_all(&buf[..n]).is_err() {
            break;
        }
        tail.extend_from_slice(&buf[..n]);
        ended.store(tail.ends_with(b"\n\x04\n"), Ordering::SeqCst);
        tail.drain(..tail.len().saturating_sub(3));
    }
    let _ = to.shutdown(Shutdown::Both);
}

/// 讀 stderr 直到出現 `line`；回傳途中的其他行。
fn wait_notice(notices: &Receiver<String>, line: &str) -> Vec<String> {
    let mut before = Vec::new();
    loop {
        match notices.recv_timeout(WAIT) {
            Ok(found) if found == line => return before,
            Ok(other) => before.push(other),
            Err(_) => panic!("沒有出現「{line}」：{before:?}"),
        }
    }
}

/// 自行以 socket 連線的用戶端。
struct Raw {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Raw {
    fn connect(f: &Fixture, key: &str) -> (Self, String) {
        let writer = TcpStream::connect(&f.addr).unwrap();
        writer.set_read_timeout(Some(WAIT)).unwrap();
        let mut raw = Self { reader: BufReader::new(writer.try_clone().unwrap()), writer };
        raw.send(&format!("AUTH {key}\n"));
        let greeting = raw.line();
        (raw, greeting)
    }

    fn conversation(f: &Fixture, code: Option<&str>) -> (Self, Origin, String) {
        let (mut raw, greeting) = Self::connect(f, KEY);
        assert_eq!(greeting, "OK default\n");
        raw.send(&greeting::request(code));
        let line = raw.line();
        let (origin, code) = greeting::parse_answer(&line).expect("沒有回覆代號");
        (raw, origin, code.to_string())
    }

    fn send(&mut self, line: &str) {
        self.writer.write_all(line.as_bytes()).unwrap();
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        line
    }

    fn ask(&mut self, input: &str) -> String {
        self.send(&format!("{input}\n"));
        let mut reply = String::new();
        loop {
            let line = self.line();
            assert!(!line.is_empty(), "回覆結束之前斷線：{reply}");
            if line == "\u{4}\n" {
                return reply;
            }
            reply.push_str(&line);
        }
    }
}

fn files_containing(dir: &Path, needle: &str) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return found };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            found.extend(files_containing(&path, needle));
        } else if std::fs::read(&path).is_ok_and(|b| String::from_utf8_lossy(&b).contains(needle)) {
            found.push(path.display().to_string());
        }
    }
    found
}

/// AC-395-02：網路中斷後用戶端自動重連，之後的訊息接續原對話；`/clear` 過的內容不會回來。
#[test]
fn a_dropped_connection_continues_the_conversation() {
    let f = Fixture::start();
    let network = Network::to(&f.addr);
    let mut client = f.interactive_via(&network.addr);
    let notices = client.notices();
    ask(&mut client, ALPHA);
    network.cut();
    let before = wait_notice(&notices, RESUMED);
    assert!(before.contains(&"Remote control server disconnected".to_string()), "{before:?}");
    ask(&mut client, "second-input");
    let messages = last_request(&f);
    assert_eq!((messages.len(), &messages[0], &messages[2]), (3, &message("user", ALPHA), &message("user", "second-input")));

    client.send("/clear");
    ask(&mut client, "second-input after-clear");
    network.cut();
    let before = wait_notice(&notices, RESUMED);
    assert!(!before.contains(&INCOMPLETE.to_string()), "沒有進行中的訊息：{before:?}");
    ask(&mut client, "second-input");
    assert_eq!(last_request(&f)[0], message("user", "second-input after-clear"));
}

/// AC-395-03：不附代號的新連線是新的對話，沒有特別告知。
#[test]
fn a_new_client_starts_a_new_conversation() {
    let f = Fixture::start();
    let mut first = f.interactive();
    ask(&mut first, ALPHA);
    drop(first);
    let mut second = f.interactive();
    let notices = second.notices();
    ask(&mut second, "second-input");
    assert_eq!(last_request(&f), [message("user", "second-input")]);
    let lines: Vec<String> = notices.try_iter().collect();
    assert!(!lines.iter().any(|l| l == LOST || l == RESUMED), "{lines:?}");
}

/// AC-395-04：伺服器重新啟動後代號無效，開新對話並告知。
#[test]
fn a_restarted_server_reports_the_lost_conversation() {
    let mut f = Fixture::start();
    let mut client = f.interactive();
    let notices = client.notices();
    ask(&mut client, ALPHA);
    f.restart();
    wait_notice(&notices, LOST);
    ask(&mut client, "second-input");
    assert_eq!(last_request(&f), [message("user", "second-input")]);
}

/// 伺服器沒有再啟動：說明原因後正常結束，即使標準輸入還開著。
#[test]
fn the_client_ends_when_the_server_stays_down() {
    let mut f = Fixture::start();
    let mut client = f.interactive();
    let notices = client.notices();
    ask(&mut client, ALPHA);
    f.stop();
    assert!(client.wait_exit().success());
    let lines: Vec<String> = notices.iter().collect();
    assert!(lines.last().is_some_and(|l| l.starts_with("無法重新連線：Failed to connect to ")), "{lines:?}");
}

/// AC-395-06：代號不能取代金鑰；錯誤的代號看不到原對話；代號不出現在主機的檔案與 log。
#[test]
fn a_code_needs_the_key_and_must_match() {
    let f = Fixture::start();
    std::fs::write(f.dir.path().join("proj/note.txt"), "sa047-stub").unwrap();
    let (mut first, origin, code) = Raw::conversation(&f, None);
    assert_eq!((origin, code.len()), (Origin::New, 32));
    let reply = first.ask(ALPHA);
    assert!(reply.contains("first line 3") && !reply.contains(&code), "{reply}");
    drop(first);

    let (mut stranger, greeting) = Raw::connect(&f, "another-key");
    assert_eq!(greeting, "UNAUTHORIZED\n");
    let _ = stranger.writer.write_all(greeting::request(Some(&code)).as_bytes());
    let mut rest = Vec::new();
    let _ = stranger.reader.read_to_end(&mut rest);
    assert!(rest.is_empty(), "{rest:?}");

    let wrong = "0".repeat(32);
    let (mut other, origin, new_code) = Raw::conversation(&f, Some(&wrong));
    assert_eq!(origin, Origin::Lost);
    assert!(new_code != wrong && new_code != code);
    let reply = other.ask("second-input");
    assert_eq!(last_request(&f), [message("user", "second-input")]);
    assert!(!reply.contains(&code) && !reply.contains(&new_code), "{reply}");

    // 對照：正確的金鑰與代號接得回來。
    let (mut back, origin, same) = Raw::conversation(&f, Some(&code));
    assert_eq!((origin, same.as_str()), (Origin::Resumed, code.as_str()));
    back.ask("second-input");
    assert_eq!(last_request(&f)[0], message("user", ALPHA));
    assert_eq!(files_containing(f.dir.path(), &code), Vec::<String>::new());
    assert_ne!(files_containing(f.dir.path(), "sa047-stub"), Vec::<String>::new(), "對照：掃描找得到檔案內容");
}

/// AC-395-08：接管之後舊連線收到通知並關閉，之後送來的訊息不會到模型。
#[test]
fn a_takeover_closes_the_old_connection() {
    let f = Fixture::start();
    let (mut old, _, code) = Raw::conversation(&f, None);
    old.ask(ALPHA);
    let (mut new, origin, _) = Raw::conversation(&f, Some(&code));
    assert_eq!(origin, Origin::Resumed);
    assert_eq!(old.line(), "\u{4}taken-over\n");
    assert_eq!(old.line(), "", "舊連線已關閉");
    let _ = old.writer.write_all(b"SA395-OLD\n");
    new.ask("second-input");
    let messages = last_request(&f);
    assert_eq!((messages.len(), &messages[0]), (3, &message("user", ALPHA)));
    assert!(!format!("{:?}", f.requests.lock().unwrap()).contains("SA395-OLD"));
}

/// AC-395-08：伺服器還不知道舊連線已斷、而且正在回覆時，重連會中止舊的回合並接回對話。
#[test]
fn reconnecting_during_a_reply_stops_the_old_turn() {
    let f = Fixture::start();
    let network = Network::to(&f.addr);
    let mut client = f.interactive_via(&network.addr);
    let notices = client.notices();
    client.send(SLOW);
    wait_for("模型收到請求", || !f.requests.lock().unwrap().is_empty());
    let mut old = network.cut_client_side();
    wait_notice(&notices, RESUMED);
    wait_notice(&notices, INCOMPLETE);
    old.set_read_timeout(Some(WAIT)).unwrap();
    old.read_to_end(&mut Vec::new()).expect("伺服器沒有關閉舊連線");

    ask(&mut client, "second-input");
    let sent = last_request(&f);
    let all: Vec<&str> = sent.iter().map(|(_, text)| text.as_str()).collect();
    let all = all.join("\n");
    assert!(all.starts_with(SLOW) && all.contains("[Request interrupted by user]") && all.ends_with("second-input"), "{sent:?}");
    assert!(!sent.iter().any(|(role, _)| role == "assistant"), "舊回合已中止：{sent:?}");
}
