# SA-358（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-358（Low）的收緊部分：`excludedCommands` 的直譯器清單加入 `deno`、`Rscript`、`luajit`（REQ-073 FR-073-04）；不含放寬寫法的部分。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd`（分支 `SA-358-swe-ommd`，已建好）。

## 需求
- `deno eval`、`deno --eval`、`Rscript -e`、`luajit -e` 在模式為 `*` 時也留在沙箱。
- 執行腳本檔（`deno run x.ts`、`Rscript x.R`、`luajit x.lua`）可以離開。
- 其他直譯器的行為不變。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/sandbox/excluded/allow.rs`（7 處，用 Edit）

1. 舊：
```
const INTERPRETERS: [(&str, &str); 20] = [
```
新：
```
const INTERPRETERS: [(&str, &str); 23] = [
```

2. 舊：
```
    ("dash", "cs"),
```
新：
```
    ("dash", "cs"),
    ("deno", ""), // 另見 `deno_runs_a_file`
```

3. 舊：
```
    ("lua", "e"),
```
新：
```
    ("lua", "e"),
    ("luajit", "e"),
```

4. 舊：
```
    ("rbash", "cs"),
```
新：
```
    ("rbash", "cs"),
    ("Rscript", "e"),
```

5. 舊：
```
    let family = base.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
```
新：
```
    // `python3.12`、`luajit-2.1`
    let family = base.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-'));
```

6. 舊：
```
        return !piped && runs_a_file(letters, args);
```
新：
```
        return !piped && if family == "deno" { deno_runs_a_file(args) } else { runs_a_file(letters, args) };
```

7. 舊：
```
/// git 不改用其他目錄或設定檔，也不在工作目錄外建立 repo。
```
新：
```
/// `deno` 以子命令區分：`deno eval`、`deno repl` 執行行內程式碼或標準輸入（SA-358）。
///
/// 分不出選項的值與子命令，所以檢查所有參數。
fn deno_runs_a_file(args: &[Word]) -> bool {
    if let [only] = args
        && matches!(only.value.as_str(), "--version" | "-V" | "--help")
    {
        return only.literal;
    }
    let inline = |v: &str| matches!(v, "eval" | "repl" | "-") || v.starts_with("--eval") || v.starts_with("data:");
    args.iter().any(|w| !w.value.starts_with('-')) && args.iter().all(|w| w.literal && !inline(&w.value))
}

/// git 不改用其他目錄或設定檔，也不在工作目錄外建立 repo。
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/sandbox/excluded/tests.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn every_segment_must_match() {
```
新：
```
/// AC-073-05 的直譯器部分（SA-358）：行內程式碼留在沙箱，執行腳本檔可以離開。
#[test]
fn deno_rscript_and_luajit() {
    let leaves = [
        "deno run x.ts", "deno run --allow-net x.ts", "deno test", "deno --version", "Rscript x.R", "Rscript --vanilla x.R",
        "luajit x.lua", "luajit-2.1 x.lua", "python3 x.py",
    ];
    let stays = [
        "deno", "deno eval x", "deno --eval x", "deno --eval=x", "deno --quiet eval x", "deno --config c.json eval x", "deno repl",
        "deno run -", "deno run data:text/javascript,x", "deno run $X", "/usr/bin/deno eval x", "timeout 5 deno eval x",
        "echo x | deno run x.ts", "Rscript -e x", "Rscript --vanilla -e x", "echo x | Rscript x.R", "luajit", "luajit -e x",
        "luajit-2.1 -e x", "luajit -", "python3 -c x", "node -e x", "lua -e x",
    ];
    check(&["*"], &leaves, &stays);
    check(&["deno *", "Rscript *", "luajit *"], &["deno run x.ts"], &["deno eval x", "Rscript -e x", "luajit -e x"]);
}

#[test]
fn every_segment_must_match() {
```

## 步驟 3：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{（`python3 x.py`）可以離開，但管線右側的 shell 與直譯器一律留下，例如 `docker ps [|] sh x.sh`。}{（`python3 x.py`）可以離開，但管線右側的 shell 與直譯器一律留下，例如 `docker ps | sh x.sh`。v0.11.0 起（尚未出版），`deno eval`、`Rscript -e`、`luajit -e` 也留在沙箱；更早的版本設定 `*` 時會離開沙箱（SA-358）。}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（1 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd commit -m 'SA-358: deno、Rscript、luajit 的行內程式碼留在沙箱（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-358-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

commit 35e105323ea518d4163b2432bdca8cc2e5eea53d
第 4 項原始輸出：
(status --short 無輸出)
---
commit 35e105323ea518d4163b2432bdca8cc2e5eea53d
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 08:34:05 2026 +0800

    SA-358: deno、Rscript、luajit 的行內程式碼留在沙箱（試跑）

 docs/usage.md                                      |  2 +-
 .../src/settings/sandbox/excluded/allow.rs         | 23 +++++++++++++++++++---
 .../src/settings/sandbox/excluded/tests.rs         | 17 ++++++++++++++++
 3 files changed, 38 insertions(+), 4 deletions(-)

未跑測試


## 退回修正 1
檢查 commit 35e105323 發現 `allow.rs` 有 3 行的雙引號前面多了反斜線，無法編譯。這個檔案不應該有任何反斜線。依序用 Bash 逐字執行，每項貼原始輸出。

1. 移除反斜線。執行：
```
perl -pi -e 'BEGIN{$b=chr(92)} s/./$& eq $b ? q{} : $&/ge' /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/sandbox/excluded/allow.rs
```
2. 計算還有反斜線的行數。執行下列指令，輸出必須是 0；不是 0 就停下來回報，不要提交。
```
perl -ne 'BEGIN{$b=chr(92)} $n++ if index($_,$b)>=0; END{print $n+0, chr(10)}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/sandbox/excluded/allow.rs
```
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd diff --stat`，應只有 `allow.rs`，3 行新增、3 行刪除。
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd commit -am 'SA-358: 移除多餘的反斜線（試跑）'`
5. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-358-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
