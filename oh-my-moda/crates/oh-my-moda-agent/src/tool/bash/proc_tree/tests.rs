use super::*;

/// 一般情況：pid、ppid、pgid、狀態、啟動時間皆正確解析。
#[test]
fn parse_stat_normal() {
    let text = "1234 (bash) S 5678 1234 0 0 0 0 0 0 0 0 0 0 0 0 0 0 42 0 1234567890 777 888";
    let p = parse_stat(text).expect("應解析成功");
    assert_eq!(p.pid, 1234);
    assert_eq!(p.ppid, 5678);
    assert_eq!(p.pgid, 1234);
    assert_eq!(p.state, 'S');
    assert_eq!(p.start_time, 1234567890);
}

/// 程式名稱含空白與 `)`：從最後一個 `)` 之後切欄位。
#[test]
fn parse_stat_name_with_spaces_and_paren() {
    let text = "5678 (foo bar (baz)) R 1234 5678 0 0 0 0 0 0 0 0 0 0 0 0 0 0 42 0 9876543210 777 888";
    let p = parse_stat(text).expect("應解析成功");
    assert_eq!(p.pid, 5678);
    assert_eq!(p.ppid, 1234);
    assert_eq!(p.pgid, 5678);
    assert_eq!(p.state, 'R');
    assert_eq!(p.start_time, 9876543210);
}

/// 欄位不足回傳 None。
#[test]
fn parse_stat_insufficient_fields() {
    assert!(parse_stat("1 (a) S").is_none());
    assert!(parse_stat("1 (a) S 2 3").is_none());
    assert!(parse_stat("").is_none());
    assert!(parse_stat("no paren at all").is_none());
}

/// descendants：跨群組的子孫有列入。
#[test]
fn descendants_includes_cross_group_grandchildren() {
    let all = vec![
        Proc { pid: 100, ppid: 1, pgid: 100, state: 'S', start_time: 1 },   // shell，起點群組
        Proc { pid: 101, ppid: 100, pgid: 100, state: 'S', start_time: 2 }, // 同群組，排除
        Proc { pid: 102, ppid: 101, pgid: 102, state: 'S', start_time: 3 }, // 跨群組孫行程
        Proc { pid: 103, ppid: 102, pgid: 102, state: 'S', start_time: 4 }, // 跨群組曾孫
    ];
    let got = descendants(&all, &[100]);
    let pids: Vec<u32> = got.iter().map(|p| p.pid).collect();
    assert_eq!(pids, vec![102, 103]);
}

/// 父行程為 1 且群組不同的行程不列入（不是起點群組的子孫）。
#[test]
fn descendants_excludes_unrelated_ppid_1() {
    let all = vec![
        Proc { pid: 100, ppid: 1, pgid: 100, state: 'S', start_time: 1 },
        Proc { pid: 200, ppid: 1, pgid: 200, state: 'S', start_time: 2 }, // 無關，不列入
    ];
    let got = descendants(&all, &[100]);
    assert!(got.is_empty());
}

/// alive：以目前行程的 Proc 呼叫為 true；start_time 加 1（pid 被重複使用的情形）為 false。
#[cfg(target_os = "linux")]
#[test]
fn alive_matches_current_process() {
    let me = std::process::id();
    let text = std::fs::read_to_string(format!("/proc/{me}/stat")).expect("讀取自身 stat");
    let p = parse_stat(&text).expect("解析自身 stat");
    assert_eq!(p.pid, me);
    assert!(alive(&p), "自身應為存活");

    let mut tampered = p.clone();
    tampered.start_time = p.start_time.saturating_add(1);
    assert!(!alive(&tampered), "啟動時間不同應視為已被其他行程重複使用");
}

/// pid 1 與 ommd 自己不列入；起點群組內的行程也不列入。
#[test]
fn descendants_excludes_pid_1_and_self() {
    let my_pid = std::process::id();
    let all = vec![
        Proc { pid: 100, ppid: 1, pgid: 100, state: 'S', start_time: 1 },
        Proc { pid: 1, ppid: 0, pgid: 1, state: 'S', start_time: 2 },
        Proc { pid: my_pid, ppid: 100, pgid: 100, state: 'S', start_time: 3 },
        Proc { pid: 102, ppid: my_pid, pgid: 102, state: 'S', start_time: 4 },
    ];
    let got = descendants(&all, &[100]);
    let pids: Vec<u32> = got.iter().map(|p| p.pid).collect();
    assert!(!pids.contains(&1));
    assert!(!pids.contains(&my_pid));
    assert_eq!(pids, vec![102]);
}

/// 起點的群組已經沒有行程時，仍從已知的子孫找到它新產生的子行程；編號相同但啟動時間不同的不算。
#[test]
fn tree_keeps_following_known_descendants() {
    let proc = |pid, ppid, start_time| Proc { pid, ppid, pgid: pid, state: 'S', start_time };
    let pids = |tree: &Tree| tree.procs.iter().map(|p| p.pid).collect::<Vec<_>>();
    let mut tree = Tree { pgids: vec![500], procs: vec![proc(600, 500, 7)] };
    tree.add(&[proc(600, 1, 7), proc(700, 600, 8), proc(800, 1, 9)]);
    assert_eq!(pids(&tree), [600, 700]);

    let mut reused = Tree { pgids: vec![500], procs: vec![proc(600, 500, 7)] };
    reused.add(&[proc(600, 1, 99), proc(700, 600, 100)]);
    assert_eq!(pids(&reused), [600]);
}
