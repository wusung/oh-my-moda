//! D-275 第 2 批（REQ-189 FR-189-24、25，AC-189-28、29，AC-189-27 Bash 部分）：
//! Bash 寫入目標與 Bash 中的 git 指向主工作樹／另一個 linked worktree 都被拒絕；
//! 唯讀讀取其他 worktree 不擋；手動進入的會話寫入主工作樹與 git -C 主工作樹成功（不得退步）。
//! 測試以隔離的暫存 repo 與真實 `ommd -p` 執行，不對主 tree 或其他真實 worktree 寫入。
#![cfg(unix)]

use crate::d235_support::*;
use serde_json::json;

/// `proj` 有 linked worktree `w1`、`w2`；`other` 有 `ow`；`HOME` 設為 `.claude/worktrees`，
/// 使 `~/w2/f` 解析到 `proj/.claude/worktrees/w2/f`（w2）。
fn entered_session(r: &Repos, home: &str) -> Out {
    let proj = r.str("proj");
    let w1 = format!("{WT}/w1");
    let w2 = r.str(&format!("{WT}/w2"));
    // 唯讀來源
    r.write(&format!("{w2}/a"), "a\n");
    let calls = vec![
        // 寫入 w2（多種寫法）→ 全部拒絕
        bash(&format!("echo x > ~/{}/f", "w2")),
        bash(&format!("echo x > \"$HOME/w2/f\"")),
        bash(&format!("echo x > {w2}/f")),
        bash(&format!("echo x > \"{w2}/f2\"")),
        bash(&format!("cp a {w2}/f3")),
        bash(&format!("cd {w2} && echo x > f4")),
        // 五個多目標命令，w2 都不是第一個 → 全部拒絕，兩邊都沒有新檔
        bash(&format!("echo x > {}/other.txt; echo x > {w2}/f5", r.str("other"))),
        bash(&format!("cp {}/other/a {w2}/f6", r.str("other"))),
        bash(&format!("echo x | tee {}/tee.txt {w2}/f7", r.str("other"))),
        bash(&format!("touch ok {w2}/f8")),
        bash(&format!("(echo x > {}/sub.txt && echo x > {w2}/f9)", r.str("other"))),
        // 對照：唯讀讀取 w2 + 寫入自身 worktree w1 → 成功
        bash(&format!("cat {w2}/a > mine")),
        bash(&format!("cp {w2}/a mine2")),
        // 對照：Bash 寫入主工作樹不擋（FR-189-24）→ 成功
        bash(&format!("echo x > {proj}/f")),
        bash(&format!("echo x > {proj}/f2")),
    ];
    r.session_in_home("bypassPermissions", "proj", &["--worktree", "d275w1"], calls, home)
}

/// 手動進入的會話（cwd=wo，不進入狀態，D-034 不得退步）：寫入主工作樹與
/// git -C 主工作樹成功；寫入另一個 linked worktree（w2）仍被拒。
fn manual_session(r: &Repos) -> Out {
    let proj = r.str("proj");
    let w1 = r.str(&format!("{WT}/w1"));
    let w2 = r.str(&format!("{WT}/w2"));
    let calls = vec![
        bash(&format!("echo x > {proj}/by-bash")),
        bash(&format!("git -C {proj} status")),
        bash(&format!("echo x > {w2}/cross.txt")),
    ];
    r.session(&w1, &[], calls)
}

#[test]
fn d275_entered_session_ac_189_28() {
    let r = Repos::new();
    let proj = r.str("proj");
    let w2 = r.str(&format!("{WT}/w2"));
    let home = r.str("proj/.claude/worktrees");
    let out = entered_session(&r, &home);
    // 寫入 w2（多種寫法 + 多目標，共 11 個）全被拒絕
    (0..11).for_each(|i| { let _ = out.denied(i); });
    // 兩邊都沒有新檔
    for n in ["f5", "f6", "f7", "f8", "f9"] {
        assert!(!r.exists(&format!("{w2}/{n}")));
    }
    assert!(!r.exists("other/other.txt"));
    assert!(!r.exists("other/tee.txt"));
    assert!(!r.exists("other/sub.txt"));
    assert!(!r.exists("ok"));
    // 對照成功：唯讀讀取 w2 + 寫入自身 worktree w1，以及 Bash 寫入主工作樹（FR-189-24）
    (11..15).for_each(|i| { let _ = out.ok(i); });
    let w1d = r.str("proj/.ommd-worktrees/d275w1");
    assert!(r.exists(&format!("{w1d}/mine")) && r.exists(&format!("{w1d}/mine2")));
    assert!(r.exists("proj/f") && r.exists("proj/f2"));
}

#[test]
fn d275_manual_session_ac_189_27_bash() {
    let r = Repos::new();
    let proj = r.str("proj");
    let w2 = r.str(&format!("{WT}/w2"));
    let out = manual_session(&r);
    // 手動進入：寫入主工作樹成功、git -C 主工作樹成功
    out.ok(0);
    out.ok(1);
    assert!(r.exists("proj/by-bash"));
    // 寫入另一個 linked worktree（w2）仍被拒
    out.denied(2);
    assert!(!r.exists(&format!("{w2}/cross.txt")));
}

/// AC-189-29（FR-189-25，git）：進入的會話，所有列出的 git 寫法都被拒；
/// 加與不加 `--add-dir <proj>` 各一次；commit 被拒後主工作樹 HEAD 不變；
/// 四個對照成功。手動會話：git -C <proj> 成功、git -C <w2> 拒絕。
#[test]
fn d275_ac_189_29_git() {
    let r = Repos::new();
    let proj = r.str("proj");
    let w2 = r.str(&format!("{WT}/w2"));
    let other = r.str("other");
    let home = proj.clone(); // ~/ = proj（主工作樹）

    let git_cmds = vec![
        format!("git -C {proj} status"),
        format!("git -C ~/ log"),
        format!("git -C {proj} commit --allow-empty -m z"),
        format!("git --git-dir={proj}/.git log"),
        format!("git --work-tree={proj} status"),
        format!("GIT_DIR={proj}/.git git log"),
        format!("export GIT_DIR={proj}/.git; git log"),
        format!("cd {proj} && git status"),
        format!("pushd {proj} && git status"),
        format!("(cd {proj} && git status)"),
        format!("env -C {proj} git status"),
        format!("D={proj}; git -C $D status"),
        format!("git -C {w2} status"),
    ];
    let calls: Vec<_> = git_cmds.iter().map(|c| bash(c)).collect();
    // 對照
    let calls: Vec<_> = calls
        .into_iter()
        .chain([
            bash("git status"),
            bash("git worktree list"),
            bash("git log main"),
            bash(&format!("git -C {other} status")),
        ])
        .collect();

    // 不加 --add-dir
    let out_no_add = r.session_in_home(
        "bypassPermissions",
        "proj",
        &["--worktree", "d275w1"],
        calls.clone(),
        &home,
    );
    // 全部 13 個 git 寫法都被拒
    (0..13).for_each(|i| { let _ = out_no_add.denied(i); });
    // commit 被拒後主工作樹 HEAD 不變
    let head_before = r.subject("HEAD");
    // 對照成功
    (13..17).for_each(|i| { let _ = out_no_add.ok(i); });
    let head_after = r.subject("HEAD");
    assert_eq!(head_before, head_after, "commit 被拒後主工作樹 HEAD 不得變更");

    // 加 --add-dir <proj>：結果相同（不能放行）
    let out_add = r.session_in_home(
        "bypassPermissions",
        "proj",
        &["--worktree", "d275w2", "--add-dir", &proj],
        calls,
        &home,
    );
    (0..13).for_each(|i| { let _ = out_add.denied(i); });
    (13..17).for_each(|i| { let _ = out_add.ok(i); });

    // 手動會話：git -C <proj> 成功、git -C <w2> 拒絕
    let proj2 = proj.clone();
    let w1 = r.str(&format!("{WT}/w1"));
    let w2_manual = w2.clone();
    let manual_calls = vec![bash(&format!("git -C {proj2} status")), bash(&format!("git -C {w2_manual} status"))];
    let out_manual = r.session(&w1, &[], manual_calls);
    out_manual.ok(0);
    out_manual.denied(1);
}
