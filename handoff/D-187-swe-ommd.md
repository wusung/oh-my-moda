# D-187 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-187（defect，安全，Medium）：ommd 啟動的命令可從 `/proc/<ommd 的 PID>/environ` 讀到主程序的金鑰環境變數。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd`（分支 `D-187-swe-ommd`，已建好）。

## 需求與做法
- Linux 上，ommd 啟動的子程序不得從 `/proc` 讀到 ommd 程序的 `environ` 與 `mem`。
- 做法：ommd 啟動時呼叫 `prctl(PR_SET_DUMPABLE, 0)`。子程序 `exec` 後會自動恢復成可 dump，所以 `ps`、`kill` 與子程序本身不受影響。
- 副作用：其他程序也讀不到 ommd 的 `/proc/<pid>/exe`，所以 `background/identity.rs` 的後備判斷要改。

## 規則
- 所有指令用 Bash tool 實際執行；改既有檔先 Read 再 Edit，新檔用 Write；路徑一律用絕對路徑。
- Edit 的 `old_string` 只放要改的行，不要刪掉相鄰的 `use` 或註解。程式碼照下文逐字抄，引號前不要加反斜線。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列檔案。

`W` 代表 `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd`，`C` 代表 `W/oh-my-moda/crates`，執行時請換成完整路徑。

## 步驟 1：新檔 `C/oh-my-moda-config/src/env/process_guard.rs`
```rust
//! D-187：不讓 ommd 啟動的命令從 `/proc` 讀到 ommd 程序的金鑰。

/// 把目前的程序設為不可 dump：同一使用者的其他程序讀不到它的 `/proc/<pid>/environ` 與 `mem`。
///
/// 須在程式一開始呼叫。fork 出的 ommd 程序會沿用；`exec` 其他程式後由核心恢復，子程序不受影響。
/// 副作用：其他程序也讀不到 `exe`、`cwd`，不能附加除錯器，當掉時不產生 core dump。
/// 只在 Linux 有作用；參數固定，呼叫不會失敗，因此不檢查結果。
pub fn hide_process_memory() {
    #[cfg(target_os = "linux")]
    // SAFETY: 只改變目前程序的 dumpable 屬性，不涉及指標。
    unsafe {
        let zero: libc::c_ulong = 0;
        libc::prctl(libc::PR_SET_DUMPABLE, zero, zero, zero, zero);
    }
}
```

## 步驟 2：`C/oh-my-moda-config/src/env.rs`
`pub mod subprocess;` 的上一行加：
```rust
pub mod process_guard;
```

## 步驟 3：`C/oh-my-moda-cli/src/main.rs`
此檔剛好 200 行，已達上限，**不可增加行數**。把這一行：
```rust
    unsafe { oh_my_moda_config::trust::take_env_request() }; // SAFETY: 尚未建立其他執行緒（D-113）
```
換成同一行：
```rust
    oh_my_moda_config::env::process_guard::hide_process_memory(); unsafe { oh_my_moda_config::trust::take_env_request() }; // D-187；SAFETY: 尚未建立其他執行緒（D-113）
```

## 步驟 4：`C/oh-my-moda-cli/src/commands/background/identity.rs`（2 處）
1. 檔頭註解 `//!   records) fall back to `/proc/<pid>/exe` being this same ommd binary.` 的下一行加：
```rust
//!   ommd processes hide their `exe` (D-187); then the process name is compared.
```
2. Linux 版的 `same_executable`（`#[cfg(target_os = "linux")]` 下方那個，內容有 `let theirs`）整個函式換成下列兩個函式；它上方的 `///` 註解與 `#[cfg(target_os = "linux")]` 保留：
```rust
fn same_executable(pid: i32) -> bool {
    let theirs = std::fs::canonicalize(format!("/proc/{pid}/exe"));
    let ours = std::env::current_exe().and_then(std::fs::canonicalize);
    match (theirs, ours) {
        (Ok(a), Ok(b)) => a == b,
        (Err(e), _) if e.kind() == std::io::ErrorKind::PermissionDenied => same_name(pid),
        _ => false,
    }
}

/// `pid` has the same process name as this one; `comm` stays readable when `exe` is not.
#[cfg(target_os = "linux")]
fn same_name(pid: i32) -> bool {
    let name = |p: &str| std::fs::read_to_string(format!("/proc/{p}/comm")).ok();
    let ours = name("self");
    ours.is_some() && name(&pid.to_string()) == ours
}
```

## 步驟 5：`C/oh-my-moda-cli/src/commands/background/identity/tests.rs`
`mod linux` 內，檔尾最後兩個右大括號之間（`legacy_record_falls_back_to_executable_check` 的右大括號之後、`mod linux` 的右大括號之前）加：
```rust

    /// D-187: the fallback for a hidden `exe` compares process names.
    #[test]
    fn hidden_executable_falls_back_to_process_name() {
        let (child, pid) = spawn_sleep();
        assert!(!same_name(pid));
        assert!(same_name(std::process::id() as i32));
        cleanup(child);
    }
```

## 步驟 6：新檔 `C/oh-my-moda-cli/tests/d187_proc_environ.rs`
```rust
//! D-187：ommd 啟動的命令不得從 `/proc` 讀到 ommd 程序的環境與記憶體。
#![cfg(target_os = "linux")]

mod sa314_support;

use sa314_support::{bash, Env};
use serde_json::json;

/// 往上找到 ommd 程序，回報能否開啟它的 `environ` 與 `mem`；`self` 為對照。
const PROBE: &str = r#"
p=$PPID
while [ "$p" -gt 1 ] && [ "$(cat /proc/$p/comm)" != ommd ]; do
  p=$(awk '/^PPid:/{print $2}' /proc/$p/status)
done
echo "name=$(cat /proc/$p/comm)"
check() { if (: < "$2") 2>/dev/null; then echo "$1=readable"; else echo "$1=denied"; fi; }
check self /proc/$$/environ
check environ /proc/$p/environ
check mem /proc/$p/mem
"#;

const EXPECTED: &str = "name=ommd\nself=readable\nenviron=denied\nmem=denied";

/// 寫出探測腳本，回傳執行它的命令。
fn probe(env: &Env) -> String {
    let script = env.at("probe.sh");
    std::fs::write(&script, PROBE).unwrap();
    format!("sh '{}'", script.display())
}

#[test]
fn bash_command_cannot_read_the_ommd_process() {
    let env = Env::new();
    let command = probe(&env);
    let run = env.print(&[], vec![bash(&command)]);
    assert_eq!(run.exec(0).stdout.trim(), EXPECTED);
}

#[test]
fn hook_cannot_read_the_ommd_process() {
    let env = Env::new();
    let out = env.at("hook.txt");
    let command = format!("{} > '{}'", probe(&env), out.display());
    let env = env.setting("hooks", json!({"Stop": [{"hooks": [{"type": "command", "command": command}]}]}));
    env.print(&[], Vec::new());
    assert_eq!(std::fs::read_to_string(out).unwrap().trim(), EXPECTED);
}
```

## 步驟 7：`W/docs/usage.md`（「Bash 工具與 hook 的子程序環境移除憑證變數」一節，2 處）
1. 安全提醒那一行，把「預計 v0.11.0 修正（D-187）。」換成「v0.11.0 起，Linux 上的命令不能再從 `/proc` 讀取 ommd 程序的環境與記憶體（D-187），但仍可能從憑證檔等其他來源取得金鑰。」
2. `其他變數（`PATH`、`HOME`、`HTTPS_PROXY`、自訂變數等）照常傳入。` 這一行之後加一個空行與下列文字：
```markdown
v0.11.0 起，Linux 上的 ommd 程序會隱藏自己的環境與記憶體（D-187）。因此同一使用者的其他程式也讀不到 ommd 的執行檔路徑與工作目錄（例如 `lsof`、`/proc/<pid>/cwd`），不能附加 `gdb`、`strace`，ommd 當掉時也不會產生 core dump。`ps`、`kill` 不受影響。
```

## 步驟 8：自查與提交
1. Bash，貼原始輸出：
   - `git -C W status --short`（應為 5 個 M、2 個 ??）
   - `git -C W diff`
   - `wc -l C/oh-my-moda-cli/src/main.rs`（必須是 200）
2. Bash：`git -C W add oh-my-moda/crates docs/usage.md`，再 `git -C W commit -m 'D-187: Linux 上隱藏 ommd 程序的環境與記憶體（試跑）'`。不 amend、不 push。
3. **用 Edit 寫進本檔**（只印在對話裡不算完成）：把檔尾的 `REPLY-PENDING` 換成 commit hash、`git show --stat HEAD` 原始輸出與未完成事項。沒有做的檢查照實寫「沒有做」。

## Reply

commit f79269e1393710df66bd59151b76ed0a267e6ef0

git show --stat HEAD 原始輸出：
commit f79269e1393710df66bd59151b76ed0a267e6ef0
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 18:14:19 2026 +0800

    D-187: Linux 上隱藏 ommd 程序的環境與記憶體（試跑）

 .../src/commands/background/identity.rs            | 15 ++++++-
 .../src/commands/background/identity/tests.rs      |  9 +++++
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs       |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/tests/d187_proc_environ.rs      | 47 ++++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-config/src/env.rs     |  1 +
 .../oh-my-moda-config/src/env/process_guard.rs     | 15 +++++++
 6 files changed, 87 insertions(+), 2 deletions(-)

未完成事項：
- 步驟 7 `docs/usage.md` 的兩處編輯未執行：目標行「預計 v0.11.0 修正（D-187）。」與「Bash 工具與 hook 的子程序環境移除憑證變數」一節，在本分支的 `usage.md` 中皆不存在（grep 無相符），故沒有做。
- 手冊規定不跑 cargo、不執行 ommd，故未進行編譯與端到端驗證（試跑成果不進系統，不 push、不通知 lead／platform）。

## 退回修正 1（OMMD-WATCH，2026-12-23）
步驟 7 沒做，是因為讀錯檔：你讀的是 `oh-my-moda/docs/usage.md`（約 150 行）。要改的是 worktree **根目錄**的 `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd/docs/usage.md`，兩處目標文字都在裡面。

1. Bash 找行號：`grep -nE '預計 v0.11.0 修正（D-187）|^其他變數（`PATH`' /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd/docs/usage.md`（應有 2 行）。
2. Read 該檔這兩行附近，照步驟 7 的文字做 2 處 Edit。
3. `/home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/env/process_guard.rs` 第 2 行現在是只有 `///` 的一行，改成空行（第 1 行 `//!` 與第 3 行 `/// 把目前的程序…` 不動）。
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd diff`（只能有這 2 個檔）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd add docs/usage.md oh-my-moda/crates`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-187-swe-ommd commit -m 'D-187: usage 說明隱藏程序資訊的影響（試跑）'`。不 amend、不 push、不跑 cargo、不執行 ommd。
6. 用 Edit 把下一行換成 commit hash 與 `git show --stat HEAD` 原始輸出。

commit c558f2186b0f0d14843af1bcdddcb3d2c7cb363b

git show --stat HEAD 原始輸出：
commit c558f2186b0f0d14843af1bcdddcb3d2c7cb363b
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 18:45:00 2026 +0800

    D-187: usage 說明隱藏程序資訊的影響（試跑）

 docs/usage.md                                                | 4 +++-
 oh-my-moda/crates/oh-my-moda-config/src/env/process_guard.rs | 2 +-
 2 files changed, 4 insertions(+), 2 deletions(-)

全部步驟已完成（試跑，未 push、不通知 lead／platform）。
