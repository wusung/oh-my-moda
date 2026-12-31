**Task ID:** SA-178
**PR:** #1102 https://github.com/wusung/oh-my-moda/pull/1102
**分支：** SA-178-swe-20262781
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-20262781
**Head：** e9e3b6cdc58e78ec0f3d168f33959e3b6cb7124d
**標題：** 會話開始時帶入 MEMORY.md
**開立：** task_pr.py 2026-12-31 21:06:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-178
**分支:** SA-178-swe-20262781

## 內容

主會話開始時讀取專案的 `MEMORY.md`，放進系統提示，排在 `AGENTS.md` 之後，格式與 Claude Code 2.1.357 的實測相同（REQ-178 第 1 段）。

- 專案以 git 根目錄決定，子目錄與 worktree 用同一份。
- 最多 200 行、25,000 個字元，超過時在最後註明少了哪些行。
- `autoMemoryEnabled: false` 或 `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` 可關閉，執行結束的自動擷取也一併停止。
- 子代理、`--bare`、`--safe-mode` 不帶入。
- `ommd memory` 不帶 `--project` 時，改以 git 根目錄決定專案。先前在子目錄寫入的記憶要用 `--project <舊名稱>` 讀取。

## 還沒做（第 2 段）

`autoMemoryDirectory`、`modified` 欄位、超過上限時寫入報錯、`ommd memory path`、原子寫入、教模型寫記憶的系統提示段落、`--bare` 時停止自動擷取。

## 測試

Commit `e9e3b6cdc`：

- oh-my-moda-config `--lib`：1305 項通過（run 52967934487）
- oh-my-moda-agent `--lib`：1666 項通過（run 52968221219）
- oh-my-moda-cli `sa178_`：8 項通過（run 52968532913）
- oh-my-moda-cli `memory`：38 項通過（run 52968830159）
- oh-my-moda-cli `claudemd_injection`：7 項通過（run 52969153128）
- oh-my-moda-cli `sa347_`：97 項通過（run 52969404179）
- oh-my-moda-cli `d169_`：4 項通過（run 52969731292）

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1102 9046f1a67a85b32963e218ef8299066b91bdc6ab（pr_merge.py）
