**Task ID:** SA-178（第 2 段 C）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium
**前置：(1) B 段合入 main (2) sa 補測下列兩項 CC 行為。兩者都滿足才能派。**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-<n>`（`<wt>`，分支 `SA-178-swe-<n>`，從 main 建）

# 寫記憶的系統提示、超限、`modified`、原子寫入

依據：`SA-178-seg2-lead.md` 檔尾裁決、REQ-178。路徑在 `<wt>/oh-my-moda/crates/`；行號開工時重核。

## 要先補的實測（sa）

1. 模型以 `Write`／`Edit` 寫記憶時，CC 是否補 `modified`、超限是否回錯誤。
2. 超過 200 字元的 key 截斷加雜湊（REQ-069 實測）所用演算法。

## 做法

1. 寫後 `MEMORY.md` 超限（200 行或 **25,000 字元**，pm 裁決；沿用 `agent/src/auto_memory.rs` 的判定）：檔案保留；CLI 回非 0 並要求重寫索引；擷取只印 `warning:`（用 `terminal_output::print`）。
2. 擷取檔加 `metadata.modified`（UTC `YYYY-MM-DDTHH:MM:SSZ`）。
3. CLI 與擷取寫檔改為同目錄暫存檔＋rename；暫存檔名不得以 `.md` 結尾。連結規則沿用 A 段。
4. 加入教模型寫記憶的系統提示段落（參考 `<wt>/oh-my-moda/docs/architecture/SA-178/cc-2.1.357-system-section.txt`，自行撰寫、不照抄）；關閉、`--bare`、`--safe-mode`、子代理不帶。內容須固定，不放日期或路徑以外的變動值；Reply 說明對提示快取的影響。
5. `agent.rs` 800 行，淨增須為 0。

## 測試（先寫，確認修正前失敗；`cli/tests/it/sa178_seg2c_write.rs`，依字母序登記，前綴 `sa178_`）

超限（200／201 行、25,000／25,001 字元）：檔案仍在、CLI 非 0；`modified` 格式；寫入中斷不留 `.md` 半檔；系統提示段落有／無（關閉、`--bare`、`--safe-mode`、子代理各一組），同一會話兩輪逐位元組相同。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-178:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa178_`（項數大於 0），另跑 `test oh-my-moda-agent memory`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 更新記憶一節（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-178.md`（接在檔尾）。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply
