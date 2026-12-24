# SA-378-3（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-378 第三步：啟動器沒有以 exec 執行 ommd 時，背景工作階段標示為失敗（REQ-329 FR-329-07、08）。接續 SA-378-2-swe-ommd 的 46990f23f。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd`（分支 `SA-378-3-swe-ommd`，已建好）。

## 需求
- 工作行程經由啟動器啟動時，把自己的行程編號寫入背景紀錄。
- 啟動器結束而 ommd 沒有接手，或 30 秒內沒有執行 ommd：結束同一行程群組的其他行程，原因寫在輸出最後，狀態為 failed。
- 等待 ommd 結束的啟動器視為正常；沒有設定啟動器時行為不變。
- 不做：Windows 的 debug log。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/startup.rs`
```
//! SA-378（REQ-329 FR-329-07）：確認啟動器以 `exec` 執行 ommd；否則工作階段標示為失敗。

use super::process::wait_until;
use super::store::BackgroundSessionStore;
use oh_my_moda_config::settings::process_wrapper::PROCESS_WRAPPER_ENV;
use std::process::{Child, Command};
use std::thread::JoinHandle;
use std::time::Duration;

/// 啟動器最多可用多久才執行 ommd。
const LIMIT: Duration = Duration::from_secs(30);
const ENDED: &str = r#"Error: the background launcher ended before ommd took its place; it must end with exec "$@""#;
const TIMED_OUT: &str = r#"Error: the background launcher did not start ommd within 30 seconds; it must end with exec "$@""#;

/// `cmd` 由 `launcher::command` 建立，而且經過啟動器。
pub(super) fn uses_launcher(cmd: &Command) -> bool {
    cmd.get_envs().any(|(key, _)| key == PROCESS_WRAPPER_ENV)
}

/// 等到工作行程結束，回傳結束碼。啟動器沒有正常執行 ommd 時回原因。
pub(super) fn wait(child: &mut Child, store: &BackgroundSessionStore, id: &str) -> Result<Option<i32>, &'static str> {
    let reported = || store.find(id).and_then(|record| record.worker_pid);
    if !wait_until(LIMIT, || !matches!(child.try_wait(), Ok(None)) || reported().is_some()) {
        return Err(TIMED_OUT);
    }
    let code = child.wait().ok().and_then(|status| status.code());
    match reported() {
        // 等待 ommd 結束的啟動器：行程編號不同，但 ommd 也已經結束。
        Some(pid) if pid == child.id() as i32 || !in_own_group(pid) => Ok(code),
        _ => Err(ENDED),
    }
}

/// 啟動器留下的行程仍在本工作階段的群組中。
fn in_own_group(pid: i32) -> bool {
    // SAFETY: 兩者都只查詢群組編號。
    unsafe { libc::getpgid(pid) == libc::getpgrp() }
}

/// 結束群組中的其他行程，把原因寫入工作階段的輸出，並標示為失敗。
pub(super) fn fail(store: &BackgroundSessionStore, id: &str, reason: &str, output: [&JoinHandle<()>; 2]) -> ! {
    // SAFETY: 監督行程在 setsid 建立的群組中，成員都屬於這個工作階段；自己先忽略 SIGTERM。
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_IGN);
        libc::kill(0, libc::SIGTERM);
    }
    // 先收完啟動器的輸出，原因才會在最後。
    wait_until(Duration::from_secs(2), || output.iter().all(|pump| pump.is_finished()));
    eprintln!("{reason}");
    if let Some(mut record) = store.find(id) {
        if record.status == "running" {
            record.status = "failed".to_string();
        }
        record.exit_code = Some(1);
        let _ = store.save(&record);
    }
    // SAFETY: 同上；連同自己一起結束，不留下忽略 SIGTERM 的行程。
    unsafe { libc::kill(0, libc::SIGKILL) };
    std::process::exit(1)
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/mod.rs`（1 處，用 Edit）

1. 舊：
```
mod rm;
```
新：
```
mod rm;
#[cfg(unix)]
mod startup;
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/store.rs`（2 處，用 Edit）

1. 舊：
```
    /// Worker exit code once
```
新：
```
    /// 經由啟動器執行的工作行程回報的行程編號（REQ-329 FR-329-07）；監督行程啟動它之前清除。
    #[serde(default)]
    pub worker_pid: Option<i32>,
    /// Worker exit code once
```

2. 舊：
```
    let (Some(record_id), Some(conversation)) =
        (super::trust::link(super::trust::LinkKind::Worker), conversation)
    else {
        return;
    };
    let store = BackgroundSessionStore::with_default_dir();
    if let Some(mut record) = Uuid::parse_str(record_id).ok().and_then(|id| store.get(&id)) {
        record.conversation_id = Some(conversation.to_string());
        let _ = store.save(&record);
    }
}
```
新：
```
    if let Some(conversation) = conversation {
        edit_worker_record(|record| record.conversation_id = Some(conversation.to_string()));
    }
}

/// 工作行程開始執行時回報自己的行程編號；沒有設定啟動器時不需要。
pub(super) fn note_worker_started() {
    if std::env::var_os(oh_my_moda_config::settings::process_wrapper::PROCESS_WRAPPER_ENV).is_some() {
        edit_worker_record(|record| record.worker_pid = Some(std::process::id() as i32));
    }
}

/// 修改本工作行程的紀錄；不是背景工作行程時不做任何事。
fn edit_worker_record(edit: impl FnOnce(&mut BackgroundSessionRecord)) {
    let Some(record_id) = super::trust::link(super::trust::LinkKind::Worker) else { return };
    let store = BackgroundSessionStore::with_default_dir();
    if let Some(mut record) = Uuid::parse_str(record_id).ok().and_then(|id| store.get(&id)) {
        edit(&mut record);
        let _ = store.save(&record);
    }
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/daemon.rs`（5 處，用 Edit）

1. 舊：
```
    if link(LinkKind::Worker).is_some() {
        return;
```
新：
```
    if link(LinkKind::Worker).is_some() {
        super::store::note_worker_started();
        return;
```

2. 舊：
```
        record.exit_code = None;
```
新：
```
        record.exit_code = None;
        record.worker_pid = None;
```

3. 舊：
```
        let spawned = super::super::launcher::command().and_then(|mut cmd| {
```
新：
```
        let mut wrapped = false;
        let spawned = super::super::launcher::command().and_then(|mut cmd| {
            wrapped = startup::uses_launcher(&cmd);
```

4. 舊：
```
                let status = child.wait();
                let _ = out.join();
                let _ = err.join();
                status.ok().and_then(|s| s.code()).unwrap_or(1)
```
新：
```
                let code = if wrapped {
                    startup::wait(&mut child, store, &record.id)
                        .unwrap_or_else(|e| startup::fail(store, &record.id, e, [&out, &err]))
                } else {
                    child.wait().ok().and_then(|s| s.code())
                };
                let _ = out.join();
                let _ = err.join();
                code.unwrap_or(1)
```

5. 舊：
```
mod unix {
    use super::*;
```
新：
```
mod unix {
    use super::*;
    use super::super::startup;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa378_process_wrapper.rs`（1 處，用 Edit）

1. 舊：
```
/// FR-329-09：只顯示路徑
```
新：
```
/// 以內容為 `body` 的啟動器執行 `--background`，回傳短識別碼。
fn start_with(sb: &Sandbox, body: &str, args: &[&str]) -> String {
    let command = sb.script("launch", body).display().to_string();
    sb.write(USER, &json!({"processWrapper": command}).to_string());
    let r = sb.run(&[&["--background", "--trust-workspace"], args].concat());
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    sb.records()[0]["short_id"].as_str().unwrap().to_string()
}

/// FR-329-07（AC-329-06）：另開子行程後結束，或沒有執行 ommd 就結束。
#[test]
fn a_launcher_that_does_not_exec_marks_the_session_failed() {
    for body in [r#"echo BOOM; "$@" & exit 0"#, "echo BOOM; exit 3"] {
        let sb = Sandbox::new();
        let id = start_with(&sb, body, &[SLOW]);
        wait_for("標示為失敗", || sb.record(&id)["status"] == "failed");
        let agents = sb.run(&["agents"]).stdout;
        assert!(agents.contains("failed"), "{agents}");
        let logs = sb.run(&["logs", &id]).stdout;
        let reason = logs.find(r#"it must end with exec "$@""#).unwrap_or_else(|| panic!("{logs}"));
        assert!(logs.find("BOOM").is_some_and(|at| at < reason), "{logs}");
        let group = sb.record(&id)["pgid"].as_i64().unwrap() as i32;
        // SAFETY: 訊號 0 只檢查群組是否還有行程。
        wait_for("沒有殘留行程", || unsafe { libc::killpg(group, 0) } != 0);
    }
}

/// FR-329-08（AC-329-07）：啟動器執行期間，工作階段不得顯示為已結束。
#[test]
fn a_slow_launcher_keeps_the_session_running() {
    let sb = Sandbox::new();
    let id = start_with(&sb, r#"sleep 3; exec "$@""#, &[SLOW]);
    let agents = sb.run(&["agents"]).stdout;
    assert!(agents.contains("running"), "{agents}");
    assert!(sb.record(&id)["worker_pid"].is_null());
    wait_for("工作行程開始", || sb.record(&id)["conversation_id"].is_string());
    assert_eq!(sb.record(&id)["status"], "running");
}

/// 等待 ommd 結束的啟動器可以使用，結束碼照常記錄。
#[test]
fn a_launcher_that_waits_for_ommd_is_accepted() {
    let sb = Sandbox::new();
    let id = start_with(&sb, r#""$@"; exit $?"#, &["-p", "hi"]);
    wait_for("工作階段結束", || sb.record(&id)["exit_code"].is_i64());
    let record = sb.record(&id);
    assert_eq!((&record["status"], &record["exit_code"]), (&json!("exited"), &json!(0)), "{record}");
}

/// FR-329-09：只顯示路徑
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/並保留環境變數與工作目錄。設定無效時不啟動/並保留環境變數與工作目錄；`--bg` 與 `respawn` 的啟動器沒有這樣做，或 30 秒內沒有執行 ommd 時，該工作階段標示為 `failed`，原因見 `ommd logs`。設定無效時不啟動/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd status --short`（應為 5 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd commit -m 'SA-378: 啟動器沒有以 exec 執行 ommd 時標示失敗（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-3-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-378-3-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

8e1c551bf3f7b5a24e3c2427d1d7bafa1c057509

```
---STATUS DONE---
commit 8e1c551bf3f7b5a24e3c2427d1d7bafa1c057509
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 13:42:56 2026 +0800

    SA-378: 啟動器沒有以 exec 執行 ommd 時標示失敗（試跑）

 docs/usage.md                                      |  2 +-
 .../src/commands/background/daemon.rs              | 14 ++++-
 .../oh-my-moda-cli/src/commands/background/mod.rs  | 2 +
 .../src/commands/background/startup.rs             | 60 ++++++++++++++++++++++
 .../src/commands/background/store.rs               | 25 ++++++---
 .../oh-my-moda-cli/tests/sa378_process_wrapper.rs  | 49 ++++++++++++++++++
 6 files changed, 143 insertions(+), 9 deletions(-)
```

未跑測試
