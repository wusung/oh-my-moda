# SA-182-6（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-182 第六步：`--add-dir` 目錄的規則（REQ-182 FR-182-10 的後半）。接續 SA-182-5-swe-ommd 的 c17113855。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd`（分支 `SA-182-6-swe-ommd`，已建好）。

## 需求
- 環境變數 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時，載入 `--add-dir` 目錄 `.claude/rules/` 中沒有 `paths` 的規則，排在專案規則之後。
- 這些目錄中有 `paths` 的規則不載入。
- 專案本身也列在 `--add-dir` 時不重複載入。
- 不做：`trustedExternalRules`、`--add-dir` 目錄的 AGENTS.md。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`（7 處，用 Edit）

1. 舊：
```
    let (rules, warnings) = load(cwd, home, project_enabled());
```
新：
```
    let (rules, warnings) = load(cwd, home, project_enabled(), added_dirs());
```

2. 舊：
```
/// `paths` 與 `touched` 任一個檔案相符的規則。讀不到的規則在啟動時已警告，這裡略過。
```
新：
```
/// 設定 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時，`--add-dir` 的目錄也有規則。
fn added_dirs() -> &'static [PathBuf] {
    let enabled = oh_my_moda_config::env::lookup_env("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD");
    if crate::unchecked_action::is_truthy(enabled.as_deref()) { oh_my_moda_config::add_dir::cli_dirs() } else { &[] }
}

/// `paths` 與 `touched` 任一個檔案相符的規則；`--add-dir` 目錄中帶 `paths` 的規則不載入。
/// 讀不到的規則在啟動時已警告，這裡略過。
```

3. 舊：
```
    for (tag, path, base) in files(cwd, home, project_enabled()) {
```
新：
```
    for (tag, path, base) in files(cwd, home, project_enabled(), &[]) {
```

4. 舊：
```
fn load(cwd: &Path, home: &Path, project: bool) -> (Vec<String>, Vec<String>) {
```
新：
```
fn load(cwd: &Path, home: &Path, project: bool, added: &[PathBuf]) -> (Vec<String>, Vec<String>) {
```

5. 舊：
```
    for (tag, path, _) in files(cwd, home, project) {
```
新：
```
    for (tag, path, _) in files(cwd, home, project, added) {
```

6. 舊：
```
fn files(cwd: &Path, home: &Path, project: bool) -> Vec<(&'static str, PathBuf, PathBuf)> {
```
新：
```
fn files(cwd: &Path, home: &Path, project: bool, added: &[PathBuf]) -> Vec<(&'static str, PathBuf, PathBuf)> {
```

7. 舊：
```
    let (mut found, mut visited) = (Vec::new(), Vec::new());
```
新：
```
    layers.extend(added.iter().map(|dir| ("add-dir rule", Some(dir.clone()), dir.join(".claude/rules"), dir.clone())));
    let (mut found, mut visited) = (Vec::new(), Vec::new());
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules/tests.rs`（2 處，用 Edit）

1. 舊：
```
        load(&self.root.join("proj"), &self.root.join("home"), project)
```
新：
```
        load(&self.root.join("proj"), &self.root.join("home"), project, &[])
```

2. 舊：
```
#[test]
fn an_unreadable_rule_only_warns() {
```
新：
```
#[test]
fn added_directories_come_last_without_scoped_rules() {
    let f = Fixture::new();
    f.write("proj/.claude/rules/p.md", "project");
    f.write("extra/.claude/rules/e.md", "extra");
    f.write("extra/.claude/rules/scoped.md", text(&["---", "paths: '*.ts'", "---", "scoped"]));
    // 專案本身也列在 `--add-dir` 時不重複。
    let added = [f.root.join("proj"), f.root.join("extra")];
    let project = f.block("project rule", "proj/.claude/rules/p.md", "project");
    let extra = f.block("add-dir rule", "extra/.claude/rules/e.md", "extra");
    let loaded = load(&f.root.join("proj"), &f.root.join("home"), true, &added);
    assert_eq!(loaded, (vec![project, extra], Vec::new()));
}

#[test]
fn an_unreadable_rule_only_warns() {
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa182_rules.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn project_rules_need_the_project_source() {
```
新：
```
/// AC-182-14：`--add-dir` 目錄的規則要設定環境變數才載入。
#[test]
fn added_directories_need_the_variable() {
    for (value, expected) in [("1", true), ("0", false)] {
        let mut sandbox = Sandbox::new();
        sandbox.env("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", value);
        sandbox.write("extra/.claude/rules/e.md", "MARK-EXTRA");
        let extra = sandbox.path("extra").display().to_string();
        let run = sandbox.run(&["--add-dir", &extra, "-p", "hi"]);
        assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
        assert_eq!(sandbox.requests().concat().contains("MARK-EXTRA"), expected, "{value}");
    }
}

#[test]
fn project_rules_need_the_project_source() {
```

## 步驟 4：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= q{- 設定環境變數 `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` 時，另外載入這些目錄的 `.claude/rules/` 中沒有 `paths` 的規則；有 `paths` 的不載入（SA-182）。} . $/ if index($_, q{- 搭配 `--bare` 時})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd diff --stat docs/usage.md`，應為 1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd commit -m 'SA-182: 載入 --add-dir 目錄的規則（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-6-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
a98c7fb0dd863cee1ebaa6e46c1fec3936e3c2dd
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd status --short：（無輸出）
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd show --stat HEAD：
commit a98c7fb0dd863cee1ebaa6e46c1fec3936e3c2dd
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 16:31:06 2026 +0800

    SA-182: 載入 --add-dir 目錄的規則（試跑）

 docs/usage.md                                        |  1 +
 .../crates/oh-my-moda-agent/src/claude_md/rules.rs   | 20 ++++++++++++++------
 .../oh-my-moda-agent/src/claude_md/rules/tests.rs    | 16 +++++++++++++++-
 .../crates/oh-my-moda-cli/tests/sa182_rules.rs       | 14 ++++++++++++++
 4 files changed, 44 insertions(+), 7 deletions(-)
未跑測試

## 退回修正 1

比對結果：4 個檔中 3 個正確。`rules.rs` 第 77 行的雙引號前多了跳脫字元，無法編譯。

規則同前：不要搜尋或閱讀其他檔案，不跑 cargo，依序完成 M1～M4。

### M1：用 Bash 執行（逐字照抄，只執行一次）
```
perl -pi -e '$b=quotemeta(chr(92)); s/$b//g if $. == 77' /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs
```

### M2：核對
Bash，貼原始輸出：`sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/claude_md/rules.rs`
必須是 `b9e27154bdb0621440cf5b6b8e9aaf9b8ba3c9109baf3aa784103f9d5fd6085a`。不同就停下來回報，不要自行改檔，不要提交。

### M3：提交
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd add oh-my-moda/crates`
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd commit -m 'SA-182: 移除多餘的跳脫字元（試跑）'`
3. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-182-6-swe-ommd show --stat HEAD`（應為 1 個檔）。

### M4：回報
用 Edit 把本檔最後一行 `FIX1-PENDING` 換成新的 commit hash、M2 與 M3 的原始輸出。

### 退回修正 1 的 Reply
（OMMD-WATCH 代寫：ommd 提交後遇模型端點逾時，沒有寫回報。）提交 9dbdbaa51，4 檔與預期相同，工作目錄乾淨。未跑測試。
