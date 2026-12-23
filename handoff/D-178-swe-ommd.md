# D-178 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-178（defect，Low，只改測試）：`g_no_browser_only_prints_url` 偶發失敗。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd`（分支 `D-178-swe-ommd`，從 main a660dd4dd 開，已建好）。

## 原因
`/home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs` 第 279-284 行的迴圈只等 `marker.exists()`。假 `xdg-open` 是 shell 指令碼，`>` 會先建立空檔再寫入內容；測試若在兩者之間讀檔，就讀到空字串。

## 修正範圍（只改這 1 個檔、這 1 個測試）
把第 279-284 行（從 `let deadline = …` 到 `assert!(opened.contains(…), …);`）換成下列內容，縮排 4 個空白：
```rust
    // shell 的 `>` 先建立空檔才寫入，因此等到 echo 寫完結尾換行，不能只等檔案出現（D-178）。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let opened = loop {
        let content = std::fs::read_to_string(&marker);
        if let Ok(text) = &content {
            if text.ends_with('\n') {
                break text.clone();
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "未帶 --no-browser 時應呼叫 xdg-open，等待逾時；記錄檔：{content:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(opened.contains("/mcp/oauth/authorize?"), "{opened}");
```
不要改：5 秒的等待上限、最後的網址斷言、前半段 `--no-browser` 的 300 毫秒等待與 `assert!(!marker.exists(), …)`、其他測試。

## Steps
1. Read 該檔第 250-290 行（用 offset 與 limit）。不需要用待辦清單工具。
2. 用 Edit 修改，不要用 Write 重寫。
3. commit 前用 Bash 執行下列指令，**把原始輸出貼進 Reply**，不要改寫成結論：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd diff`
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd 2>&1 | tail -5`（末行必須是 OK；不要調高基準）
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd diff --cached --stat`，確認只有這 1 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-178-swe-ommd commit -m "D-178: 等假 xdg-open 寫完再讀記錄檔（試跑）"`。
5. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、`--stat` 完整輸出、步驟 3 的原始輸出、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

**Commit hash:** d9b557d28

**git diff --cached --stat 完整輸出：**
```
 oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs | 16 +++++++++++++---
 1 file changed, 13 insertions(+), 3 deletions(-)
```

**步驟 3 原始輸出：**
- `git diff`（已於上文貼出）：
```
diff --git a/oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs b/oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs
index ab86a9233..2052a385b 100644
--- a/oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs
+++ b/oh-my-moda/crates/oh-my-moda-cli/tests/d053_mcp_scope.rs
@@ -276,11 +276,21 @@ fn g_no_browser_only_prints_url() {
     assert!(!marker.exists(), "--no-browser 不得啟動瀏覽器");
 
     ommd(&e, &["mcp", "login", "oa"]).env("PATH", &path).write_stdin("").assert().failure();
+    // shell 的 `>` 先建立空檔才寫入，因此等到 echo 寫完結尾換行，不能只等檔案出現（D-178）。
     let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
-    while !marker.exists() && std::time::Instant::now() < deadline {
+    let opened = loop {
+        let content = std::fs::read_to_string(&marker);
+        if let Ok(text) = &content {
+            if text.ends_with('\n') {
+                break text.clone();
+            }
+        }
+        assert!(
+            std::time::Instant::now() < deadline,
+            "未帶 --no-browser 時應呼叫 xdg-open，等待逾時；記錄檔：{content:?}"
+        );
         std::thread::sleep(std::time::Duration::from_millis(50));
-    }
-    let opened = std::fs::read_to_string(&marker).expect("未帶 --no-browser 時應呼叫 xdg-open");
+    };
     assert!(opened.contains("/mcp/oauth/authorize?"), "{opened}");
 }
```
- `python3 -I scripts/py/module_lint.py --repo ... 2>&1 | tail -5` 末行：
```
MODULE-LINT OK 787
```

**交接單沒要求但有改的地方：** 無。只改要求的 1 個檔、1 個測試（`g_no_browser_only_prints_url` 第 279-284 行）。

**未完成的步驟與原因：** 無。所有步驟（1 Read、2 Edit、3 diff+lint、4 add+commit、5 填 Reply）均已完成。未執行 `cargo` 指令，遵守交接單「不要做」項。
