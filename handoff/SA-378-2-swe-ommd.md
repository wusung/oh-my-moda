# SA-378-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-378 第二步：`ommd doctor` 顯示生效的企業啟動器（REQ-329 FR-329-09）。接續 SA-378-swe-ommd 的 fdeee004c。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd`（分支 `SA-378-2-swe-ommd`，已建好）。

## 需求
- 有設定時顯示一列：程式路徑、引數個數、設定名稱與來源。引數可能含權杖，不顯示內容。
- 設定無效時顯示原因，並計入問題數。沒有設定時不顯示。
- 不做：`/status`（ommd 沒有這個命令）、忽略專案層設定時寫 debug log、FR-329-07。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/doctor/launcher.rs`
```
//! SA-378（REQ-329 FR-329-09）：`ommd doctor` 的企業啟動器一列。

use oh_my_moda_config::settings::process_wrapper::{Launcher, resolve};

/// 設定了啟動器時的那一列與是否有問題；沒有設定時回 `None`，不顯示。
pub(super) fn line() -> Option<(String, bool)> {
    describe(resolve())
}

/// 引數可能含權杖，只顯示個數。
fn describe(resolved: Result<Option<Launcher>, String>) -> Option<(String, bool)> {
    let (text, failed) = match resolved {
        Ok(None) => return None,
        Ok(Some(l)) => (format!("{:?} with {} argument(s) (from {})", l.program, l.args.len(), l.source), false),
        Err(e) => (format!("failed ({})", e.trim_start_matches("Error: ")), true),
    };
    Some((format!("Background launcher: {text}"), failed))
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper.rs`（3 處，用 Edit）

1. 舊：
```
    pub args: Vec<String>,
    /// 設定的原文
```
新：
```
    pub args: Vec<String>,
    /// 設定名稱與來源，例如 `processWrapper, managed settings`。
    pub source: String,
    /// 設定的原文
```

2. 舊：
```
            .and_then(parse)
            .map_err(
```
新：
```
            .and_then(parse)
            .map(|launcher| Launcher { source: format!("{}, {}", self.name, self.source), ..launcher })
            .map_err(
```

3. 舊：
```
Ok(Launcher { program, args: words, raw: raw.to_string() })
```
新：
```
Ok(Launcher { program, args: words, source: String::new(), raw: raw.to_string() })
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/doctor.rs`（2 處，用 Edit）

1. 舊：
```
mod checks;
```
新：
```
mod checks;
mod launcher;
```

2. 舊：
```
    // FR-065-03 / FR-065-06: API connectivity
```
新：
```
    // REQ-329 FR-329-09：企業啟動器；沒有設定時不顯示。
    if let Some((line, failed)) = launcher::line() {
        issues += usize::from(failed);
        writeln!(out, "{line}").unwrap();
    }

    // FR-065-03 / FR-065-06: API connectivity
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa378_process_wrapper.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn an_invalid_launcher_does_not_stop_the_running_session() {
```
新：
```
/// FR-329-09：只顯示路徑、引數個數與來源；沒有設定時不顯示。
#[test]
fn doctor_shows_the_launcher_without_its_arguments() {
    let sb = Sandbox::new();
    let doctor = || sb.run(&["doctor"]).stdout;
    assert!(!doctor().contains("Background launcher"));
    sb.write(USER, &json!({"processWrapper": "/bin/sh --token FAKE-SECRET"}).to_string());
    let out = doctor();
    let want = r#"Background launcher: "/bin/sh" with 2 argument(s) (from processWrapper, user settings)"#;
    assert!(out.lines().any(|l| l == want), "{out}");
    assert!(!out.contains("FAKE-SECRET"), "{out}");
    sb.write(USER, &json!({"processWrapper": "/no/such --token FAKE-SECRET"}).to_string());
    let out = doctor();
    assert!(out.contains("Background launcher: failed (invalid processWrapper (user settings)"), "{out}");
    assert!(!out.contains("FAKE-SECRET"), "{out}");
}

#[test]
fn an_invalid_launcher_does_not_stop_the_running_session() {
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/自己輸入的 `ommd` 不經過啟動器。$/自己輸入的 `ommd` 不經過啟動器。`ommd doctor` 顯示生效的啟動器路徑、引數個數與來源，不顯示引數內容；設定無效時顯示原因。/' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd commit -m 'SA-378: doctor 顯示企業啟動器（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-378-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
46990f23f42b97aeff8a84bba9b919cbff2addbe

第 4 項原始輸出：
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd status --short（無輸出）
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-2-swe-ommd show --stat HEAD:
commit 46990f23f42b97aeff8a84bba9b919cbff2addbe
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 13:31:43 2026 +0800

    SA-378: doctor 顯示企業啟動器（試跑）

 docs/usage.md                                          |  2 +-
 .../crates/oh-my-moda-cli/src/commands/doctor.rs       |  7 +++++++
 .../oh-my-moda-cli/src/commands/doctor/launcher.rs     | 18 ++++++++++++++++++
 .../oh-my-moda-cli/tests/sa378_process_wrapper.rs      | 17 +++++++++++++++++
 .../oh-my-moda-config/src/settings/process_wrapper.rs  | 5 ++++-
 5 files changed, 47 insertions(+), 2 deletions(-)

未跑測試
