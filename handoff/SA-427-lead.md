**Task ID:** SA-427
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next3-20261231-triage.md` 第 2 節
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-403

# 子代理遇 API 錯誤時保留部分輸出

依規格實作，一張 PR、兩個 commit，各自停下等 lead 審查。FR-403-04（背景執行）不做。lead 裁決：

- 第 6 點：CLI 的 forward 路徑不納入。
- 第 7 點：本單建立 `api_error/category.rs`，之後 SA-413 共用；介面只提供錯誤類型、HTTP 狀態、能否回部分輸出。
- 第 8 點：額度用盡的 429 也回部分輸出。
- 第 1～5 點由 pm 裁決，未回覆前照預設。
- 規格「實作時確認」三點：先讀程式查明，寫進 Reply；自動壓縮後取不到先前文字時，回報現況，不要自行擴大範圍。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `SA-427:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-427.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME、假金鑰與本機 stub。錯誤訊息不得帶出憑證。

## Reply

### Lead 補充（2026-12-31）：與 SA-413 的分工

`api_error/category.rs` 只負責本單的分類。SA-413 的 `StopFailure` 對應表不同（例如串流中的 `error` 事件對應 `unknown`），之後另寫一個函式，不要為了共用而更改本單的分類結果。

### Lead 派工（2027-01-01）

**執行者：swe-20262796**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796`，分支 `SA-427-swe-20262796`，從目前的 main 開出。
- SA-415 也改了 `tool/agent.rs` 的 `build_exec_subagent`，尚未合入；本單避免重整那一段，之後合併時兩邊都保留。
- 錯誤與已產生的文字先以結構回傳，最後才組成字串：SA-420 的 PR 4 需要分開使用兩者。
