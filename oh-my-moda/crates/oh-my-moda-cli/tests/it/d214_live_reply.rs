//! D-214（REQ-315 FR-315-07，AC-315-10～12）：互動模式即時顯示回覆，中斷後保留已收到的文字。
//!
//! 在 PTY 上執行真正的 ommd；「一次送完」的基準是同一份文字以非串流 JSON 回覆的畫面。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Random, Reply, Step, Stub};
use crate::d214_support::*;
use crate::d217_support::stub::bash;
use crate::d217_support::{Sandbox, CTRL_C, ESC, MENU_HINT};
use std::time::{Duration, Instant};
use crate::d217_support;
use crate::d214_support;

const SIZE: (u16, u16) = (100, 40);
/// REQ-315 探針 `stub.py` 的 RUNALL 內容。
const RUNALL: &str = include_str!("d214_support/runall.md");

fn text(t: &str) -> Step {
    Step::Text(t.to_string())
}

/// 每段 12 個字，段號不重複；`newline` 時每段自成一個段落。
fn numbered(n: usize, newline: bool) -> Vec<String> {
    let end = if newline { "\n\n" } else { "" };
    (0..n).map(|i| format!("第{i:02}段，慢慢輸出文字{end}")).collect()
}

fn count(term: &Term, needle: &str) -> usize {
    flat(&term.screen().all()).matches(needle).count()
}

/// L1：每一段在下一段送出之前就看得到；結束後與一次送完相同。
#[test]
fn text_appears_while_streaming() {
    for newline in [true, false] {
        let pieces = numbered(12, newline);
        let steps = pieces.iter().flat_map(|p| [Step::Gate, text(p)]).chain([Step::Gate]).collect();
        let sb = Sandbox::new();
        let (stub, port) = Stub::start(vec![Reply::Stream(steps), Reply::Whole(pieces.concat())]);
        let mut term = Term::start(&sb, port, SIZE, &[]);
        term.send("go\r");
        let mut delays = Vec::new();
        for piece in &pieces {
            stub.release();
            let sent = Instant::now();
            term.wait(&format!("串流中的 {piece:?}"), |s| flat(&s.lines()).contains(piece.trim()));
            delays.push(sent.elapsed());
        }
        delays.sort();
        assert!(delays[delays.len() / 2] < Duration::from_secs(1), "{delays:?}");
        stub.release();
        term.wait_done(1);
        term.send("again\r");
        term.wait_done(2);
        let screen = term.screen();
        assert_eq!(reply_rows(&screen, 1), reply_rows(&screen, 2), "newline={newline}");
    }
}

/// L2：任何切段方式，最後的畫面與捲動紀錄（含樣式）都與一次送完相同。
#[test]
fn any_split_ends_with_the_same_screen() {
    let hostile = format!("{RUNALL}\n\n\x1b]0;evil\x07標題 \x1b[2J清除 \x1b[31m紅\x1b[0m 結尾 **未關閉");
    std::thread::scope(|scope| {
        for group in 0..4u64 {
            let hostile = &hostile;
            scope.spawn(move || {
                let mut replies = vec![Reply::Whole(hostile.clone())];
                for i in 0..6 {
                    let seed = 1 + group * 6 + i;
                    replies.push(Reply::Shredded(random_steps(hostile, seed), seed));
                }
                let turns = replies.len();
                let sb = Sandbox::new();
                let (_stub, port) = Stub::start(replies);
                let mut term = Term::start(&sb, port, (80, 24), &[]);
                for turn in 1..=turns {
                    term.send("go\r");
                    term.wait_done(turn);
                    let screen = term.screen();
                    assert_eq!(reply_rows(&screen, turn), reply_rows(&screen, 1), "group {group} turn {turn}");
                }
                let raw = String::from_utf8_lossy(&term.raw()).into_owned();
                assert!(!raw.contains("\x1b]0;evil") && !raw.contains("\x1b[2J") && !raw.contains("\x1b[31m"));
            });
        }
    });
}

/// 以隨機長度切段，停頓讓畫面在中途重繪。
fn random_steps(whole: &str, seed: u64) -> Vec<Step> {
    let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let chars: Vec<char> = whole.chars().collect();
    let (mut rest, mut steps) = (&chars[..], Vec::new());
    while !rest.is_empty() {
        let (piece, after) = rest.split_at((1 + random.below(24)).min(rest.len()));
        steps.push(Step::Text(piece.iter().collect()));
        if random.below(3) == 0 {
            steps.push(Step::Pause(random.below(60) as u64));
        }
        rest = after;
    }
    steps
}

/// 使用者訊息 `❯ go` 之後、第一個以 `row` 開頭的列之前的各列。
/// 只看 `❯ go` 之後：沒有 bwrap 的環境（例如 CI）啟動時就會印 `ommd: warning: …`。
fn rows_until<'a>(lines: &'a [String], row: &str) -> Option<&'a [String]> {
    let after = &lines[lines.iter().position(|l| l == "❯ go")? + 1..];
    Some(&after[..after.iter().position(|l| l.starts_with(row))?])
}

/// L3：中斷或斷線時，已收到的文字留在畫面一次，下方是中斷列或錯誤列。
#[test]
fn received_text_survives_interrupts_and_errors() {
    let shown = [("甲一\n\n乙二 **粗** 三\n\n丙四", "● 甲一||  乙二 粗 三||  丙四"), ("沒有換行的 **粗** 文字", "● 沒有換行的 粗 文字")];
    for (reply, expected) in shown {
        for (key, row) in [(ESC, "Interrupted · "), (CTRL_C, "Interrupted · "), ("", "ommd: ")] {
            let last = if key.is_empty() { Step::Cut } else { Step::Stall };
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(vec![Reply::Stream(vec![text(reply), Step::Gate, last])]);
            let mut term = Term::start(&sb, port, SIZE, &[]);
            term.send("go\r");
            let tail = expected.rsplit("||").next().unwrap().trim();
            term.wait("已收到的文字", |s| s.lines().iter().any(|l| l.trim().ends_with(tail)));
            stub.release();
            term.send(key);
            term.wait(row, |s| rows_until(&s.all(), row).is_some());
            term.wait("回到閒置", |s| !s.lines().iter().any(|l| l.contains('…')));
            let lines = term.screen().all();
            let between = rows_until(&lines, row).unwrap();
            // 斷線會重送（D-109 FR-168-27）：文字與錯誤列之間多一行重新開始的提示（AC-168-35）。
            let want = if key.is_empty() {
                format!("|{expected}||(connection lost; response restarted)")
            } else {
                format!("|{expected}|")
            };
            assert_eq!(between.join("|"), want, "{key:?}：\n{}", lines.join("\n"));
            // 重送後的回覆 `END` 也是 `●` 開頭，所以計數改用文字第一個詞（去掉 `● `）。
            assert_eq!(count(&term, tail.trim_start_matches("● ").split(' ').next().unwrap()), 1, "{key:?}");
        }
    }
}

/// L4：串流中輸入草稿並縮放；草稿保留，捲動紀錄沒有底部區與暫時區的殘影。
#[test]
fn resizing_keeps_the_draft_and_leaves_no_residue() {
    for newline in [true, false] {
        for sizes in [[(100, 30), (60, 30), (120, 30)], [(100, 30), (100, 16), (100, 36)], [(100, 30), (50, 20), (90, 24)], [(100, 16), (50, 16), (100, 16)]] {
            let pieces = numbered(60, newline);
            let mut steps: Vec<Step> = Vec::new();
            for part in pieces.chunks(15) {
                steps.extend(part.iter().map(|p| text(p)).chain([Step::Gate]));
            }
            let sb = Sandbox::new();
            let (stub, port) = Stub::start(vec![Reply::Stream(steps)]);
            let mut term = Term::start(&sb, port, sizes[0], &[]);
            term.send("go\r");
            term.wait("第一批文字", |s| flat(&s.lines()).contains("第14段"));
            term.send("dr草稿");
            for (i, size) in sizes.iter().enumerate().skip(1) {
                term.resize(*size);
                let drawn = |s: &screen::Screen| s.lines().iter().filter(|l| l.chars().count() == size.0 as usize && is_divider(l)).count() == 2;
                term.wait("縮放後的底部區", |s| drawn(s) && s.lines().iter().any(|l| l == "❯ dr草稿"));
                stub.release();
                let last = format!("第{:02}段", i * 15 + 14);
                term.wait(&last, |s| flat(&s.lines()).contains(&last));
            }
            (0..2).for_each(|_| stub.release());
            term.wait_done(1);
            let (lines, case) = (term.screen().all(), format!("newline={newline} {sizes:?}"));
            let shown = lines.join("\n");
            assert_eq!(lines.iter().filter(|l| is_divider(l)).count(), 2, "{case}\n{shown}");
            assert_eq!(lines.iter().filter(|l| is_mode_row(l)).count(), 1, "{case}\n{shown}");
            assert!(!lines.iter().any(|l| l.contains('↓')), "進度列殘影 {case}\n{shown}");
            assert_eq!(count(&term, "dr草稿"), 1, "{case}\n{shown}");
            // AC-315-17 的例外：縮窄時，沒有換行的長段落可以在捲動紀錄重複幾列，但不得遺失。
            let may_repeat = !newline && sizes.windows(2).any(|w| w[1].0 < w[0].0);
            for i in 0..pieces.len() {
                let n = count(&term, &format!("第{i:02}段"));
                assert!(n == 1 || (may_repeat && n > 1), "{case} 第{i:02}段 出現 {n} 次\n{shown}");
            }
        }
    }
}

/// L5：工具呼叫前後的文字與核准詢問：各出現一次、順序正確、詢問完整。
#[test]
fn text_around_tools_and_prompts_is_printed_once() {
    let sb = Sandbox::new();
    sb.settings(serde_json::json!({"permissions": {"allow": ["Bash(echo hi)"]}}));
    let (_stub, port) = Stub::start(vec![
        Reply::Stream(vec![text("先看 **一下**"), Step::Pause(250), Step::Tool(bash("t1", "echo hi"))]),
        Reply::Stream(vec![text("再建立\n\n檔案"), Step::Pause(250), Step::Tool(bash("t2", "touch made"))]),
        Reply::Stream(vec![text("全部"), Step::Pause(250), text("完成")]),
    ]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    term.wait("核准詢問", |s| s.lines().iter().any(|l| l == MENU_HINT));
    std::thread::sleep(Duration::from_millis(300)); // 詢問期間不得再有輸出
    let lines = term.screen().all();
    let at = |lines: &[String], row: &str| {
        let found: Vec<usize> = (0..lines.len()).filter(|i| lines[*i] == row).collect();
        assert_eq!(found.len(), 1, "{row:?}\n{}", lines.join("\n"));
        found[0]
    };
    let order = ["❯ go", "● 先看 一下", "● Bash(echo hi)", "● 再建立", "  檔案", "● Bash(touch made)", MENU_HINT].map(|r| at(&lines, r));
    assert!(order.is_sorted(), "{order:?}\n{}", lines.join("\n"));
    let asked = lines[order[5]..order[6]].concat();
    assert!(asked.contains("Bash command    touch made"), "{asked}");
    term.send("1");
    term.wait_done(1);
    let lines = term.screen().all();
    assert!(at(&lines, "● 全部完成") > at(&lines, "  檔案"));
    assert!(sb.ran("made"));
}

/// L6：顯示部分文字後改用替代模型重新請求（REQ-245）：舊文字留下，新的回覆另起一則。
#[test]
fn a_new_request_starts_a_new_reply() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![
        Reply::Stream(vec![text("舊的一半"), Step::Gate, Step::Error("invalid_request_error", "flagged: cryptanalysis")]),
        Reply::Stream(vec![text("新的回覆")]),
    ]);
    let mut command = sb.command(port, &["--interactive"]);
    command.env("OMMD_MODEL", "Opus 5.5");
    let mut term = Term::spawn(command, SIZE);
    term.send("go\r");
    term.wait("舊文字", |s| flat(&s.lines()).contains("●舊的一半"));
    stub.release();
    term.wait_done(1);
    let lines = term.screen().all();
    let row = |t: &str| lines.iter().position(|l| l == t).unwrap_or_else(|| panic!("{t}\n{}", lines.join("\n")));
    assert!(row("● 舊的一半") < row("● 新的回覆"));
    assert_eq!((count(&term, "舊的一半"), count(&term, "新的回覆")), (1, 1));
    assert_eq!(stub.requests().len(), 2);
}

/// 達到回合上限時，收尾文字只出現在錯誤訊息中，不會先即時顯示一次。
#[test]
fn wrap_up_text_is_printed_once() {
    let sb = Sandbox::new();
    sb.settings(serde_json::json!({"permissions": {"allow": ["Bash(echo hi)"]}}));
    let (_stub, port) = Stub::start(vec![
        Reply::Stream(vec![text("開始"), Step::Tool(bash("t1", "echo hi"))]),
        Reply::Stream(vec![text("收尾摘要"), Step::Pause(400)]),
    ]);
    let mut command = sb.command(port, &["--interactive"]);
    command.env("OMMD_MAX_ITERATIONS", "2");
    let mut term = Term::spawn(command, SIZE);
    term.send("go\r");
    term.wait("錯誤訊息", |s| flat(&s.all()).contains("Wrap-up:收尾摘要"));
    assert_eq!((count(&term, "●開始"), count(&term, "收尾摘要")), (1, 1), "{}", term.screen().all().join("\n"));
}

/// L8：CPU 時間與回覆長度接近線性（10 倍長度，平方成長會是 100 倍）。
#[test]
fn cpu_time_grows_linearly() {
    let reply = |chars: usize, newline: bool| -> String {
        let line = if newline { "一二三四五六七八九十，abcdefg\n\n" } else { "一二三四五六七八九十，abcdefgh" };
        line.repeat(chars / 20)
    };
    std::thread::scope(|scope| {
        for newline in [true, false] {
            scope.spawn(move || {
                let steps = |chars| {
                    let all: Vec<char> = reply(chars, newline).chars().collect();
                    all.chunks(12).map(|c| Step::Text(c.iter().collect())).collect()
                };
                let sb = Sandbox::new();
                let (_stub, port) = Stub::start(vec![Reply::Stream(steps(10_000)), Reply::Stream(steps(100_000))]);
                let mut term = Term::start(&sb, port, SIZE, &[]);
                let mut spent = Vec::new();
                for turn in 1..=2 {
                    let before = term.cpu();
                    term.send("go\r");
                    term.wait_done(turn);
                    spent.push((term.cpu() - before).as_secs_f64());
                }
                println!("newline={newline}：1 萬字 {:.2} 秒，10 萬字 {:.2} 秒", spent[0], spent[1]);
                assert!(spent[1] < spent[0].max(0.1) * 25.0, "newline={newline} {spent:?}");
            });
        }
    });
}
