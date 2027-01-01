**Task ID:** SA-178（第 2 段 C）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium
**前置：B 段合入 main。**（sa 補測已完成：`c1071c5e4`。）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-<n>`（`<wt>`，分支 `SA-178-swe-<n>`，從 main 建）

# 寫記憶的系統提示、超限、`modified`、原子寫入

依據：`SA-178-seg2-lead.md` 檔尾裁決、REQ-178。路徑在 `<wt>/oh-my-moda/crates/`；行號開工時重核。

## 做法（照 CC，REQ-178 末兩節）

1. 模型以 `Write`／`Edit` 寫記憶目錄內、**有 frontmatter** 的 `.md`（含 `MEMORY.md`、子目錄）時，改寫 `metadata`：`node_type: memory`、`originSessionId`、`modified`（UTC 含毫秒，覆蓋舊值）；沒有 `metadata` 就新增；沒有 frontmatter 不加。擷取寫的檔同格式。
2. `MEMORY.md` 超限（200 行或 25,000 字元）：
   - 模型路徑：**寫入成功、`tool_result` 不是錯誤**，另附固定提示要求重寫到 140 行以下；**160 行或 20,000 字元起**預警（字元版目標 17.1KB）。行數不計 frontmatter，大小按字元；只查 `MEMORY.md`，Bash 寫入不查。提示不含記憶內容、不以 `system` 角色送（pm），文字自行撰寫。
   - `ommd memory write`：維持超限回非 0（AC-178-10）。
   - 擷取：只印 `warning:`（用 `terminal_output::print`）。
3. CLI 與擷取寫檔改為同目錄暫存檔＋rename；暫存檔名不得以 `.md` 結尾。連結規則沿用 A 段。補 `metadata` 時同樣用原子寫入，保留原檔權限。
4. 加入教模型寫記憶的系統提示段落（參考 `<wt>/oh-my-moda/docs/architecture/SA-178/cc-2.1.357-system-section.txt`，自行撰寫、不照抄）；關閉、`--bare`、`--safe-mode`、子代理不帶。內容須固定，不放日期或路徑以外的變動值；Reply 說明對提示快取的影響。
5. `agent.rs` 800 行，淨增須為 0。

## 測試（先寫，確認修正前失敗；`cli/tests/it/sa178_seg2c_write.rs`，依字母序登記，前綴 `sa178_`）

超限（200／201 行、25,000／25,001 字元）與預警（159／160 行、19,999／20,000 字元）：模型路徑成功且 `tool_result` 非錯誤、CLI 超限非 0；`metadata` 三欄有／無 frontmatter、覆蓋舊 `modified`、`Edit` 後；中文按字元計；寫入中斷不留 `.md` 半檔；系統提示段落有／無（關閉、`--bare`、`--safe-mode`、子代理各一組），同一會話兩輪逐位元組相同。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-178:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa178_`（項數大於 0），另跑 `test oh-my-moda-agent memory`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 更新記憶一節（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-178.md`（接在檔尾）。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 B 段（SA-178-seg2b）合入。
