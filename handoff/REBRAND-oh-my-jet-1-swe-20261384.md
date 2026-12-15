**Task ID:** REBRAND-oh-my-jet-1
**From:** coordinator（wD:p12）
**To:** swe（swe-20261384，tab wD:t14R / pane wD:p168）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384（從 main 開，branch REBRAND-oh-my-jet-1-swe-20261384，head 67d0271c）
**cwd:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/oh-my-moda

## Background
使用者方向決定（2026-12-14）：oh my moda 的商標改為 oh my jet，分批慢慢改。第一批為使用者可見商標，歸屬 v0.7.0，與 SA-255（啟動畫面）合併處理。
PM 規劃單：handoff/REBRAND-oh-my-jet-pm.md（已裁決，結尾 `**規劃完成：2026-12-14**`）。
REQ：docs/requirements/sa/REQ-249-startup-welcome-screen.md（歡迎框標題應使用 ommd 自己的產品名稱，不得顯示「Welcome to Claude Code!」）。

## Scope（本批，第一批）
**改（使用者可見商標）：**
- 產品顯示名稱（oh my moda → oh my jet，歡迎框標題與相關提示文字）
- 歡迎框／--version／--help 文字（去掉「Claude Code」，改為 ommd 相關名稱）
- changelog 與 GitHub Release 標題
- docs/usage.md

**不改（第二批，由 lead 評估相容與遷移，舊名稱保留相容期）：**
- crate 名、執行檔名（ommd）、設定目錄
- repo 與 worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑

## Steps（依 handoff.md §4.1 A.2）
每步寫「tool＋絕對路徑＋動作＋證據」。

1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b REBRAND-oh-my-jet-1-swe-20261384 /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384 main`
   - 動作：從 main（67d0271c）新建 worktree 與分支。
   - 證據：`Preparing worktree (new branch 'REBRAND-oh-my-jet-1-swe-20261384')`，HEAD is now at 67d0271c。

2. Bash：`herdr tab create --workspace wD --label swe-20261384 --cwd /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/oh-my-moda`
   - 動作：建 herdr tab。
   - 證據：回傳 JSON，tab_id=wD:t14R，root_pane.pane_id=wD:p168。

3. Bash：`herdr pane run wD:p168 moda`
   - 動作：在 pane 啟動 moda。
   - 證據：Bash 完成無輸出（moda 已啟動）。

## Swe 執行契約
- 只改程式碼 → commit（commit 訊息必含 Task ID `REBRAND-oh-my-jet-1`）。
- 不在本機編譯，build／test 由 GitHub Actions 判定。
- 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree。
- 完成後執行：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REBRAND-oh-my-jet-1 --title "<摘要>" --body-file -`（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 handoff/REBRAND-oh-my-jet-1-merge-platform.md；不直接執行 gh、不 prompt platform）。
- 衝突或退回時，推進器通知 swe 在原分支處理；不自行合併 main。

## 驗收
- backlog REBRAND-oh-my-jet-1 列已存在（Pending，High，lead，v0.7.0）。
- 產品顯示名稱、歡迎框／--version／--help 文字、changelog、GitHub Release 標題、docs/usage.md 已改為 oh my jet；不改第二批項目。
- task PR 已開，PR 紀錄 handoff/REBRAND-oh-my-jet-1-merge-platform.md 已寫入。
