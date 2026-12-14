**Task ID:** SA-058
**PR:** #151 https://github.com/wusung/oh-my-moda/pull/151
**分支：** SA-058-swe-20261371
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261371
**Head：** 65d398e26b091c70dabd36093de22db77250ebba
**標題：** SA-058 實作 no-chrome 選項
**開立：** task_pr.py 2026-12-15 06:55:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
# SA-058 派工單（lead → swe）

**Task ID:** SA-058-swe-20261371
**From:** lead（wD:pT）
**To:** swe（wD:p15C）
**Date:** 2026-12-15
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261371
**Branch:** SA-058-swe-20261371（從 main 開）

## 背景

backlog SA-058 狀態 Pending，優先序 Medium，需實作 `--no-chrome` 選項（REQ-058-no-chrome）。

REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-058-no-chrome.md

FR 摘要：
- FR-058-01：系統必須接受 `--no-chrome` 選項作為啟動參數
- FR-058-02：當同時指定 `--chrome` 和 `--no-chrome` 時，--no-chrome 優先
- FR-058-03：當指定 `--no-chrome` 時，系統必須不嘗試啟動或連接到 Chrome 瀏覽器介面

AC 摘要：
- AC-058-01：執行 `claude --no-chrome --print "test"` 時，系統不應該嘗試啟動 Chrome 瀏覽器
- AC-058-02：執行 `claude --chrome --no-chrome --print "test"` 時，以 --no-chrome 為準
- AC-058-03：在一般使用中（未指定 --chrome），添加 --no-chrome 不應該改變系統行為

## Steps（依 skill reference/handoff.md §4.1 A.2）

1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261371/docs/notes/swe/SA-058.md（若存在，讀取之前被退回時 swe 自己寫的筆記，不要重犯；不存在則略過）
2. 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261371/oh-my-moda 內改程式碼，實作 `--no-chrome` 選項（clap 參數定義＋啟動邏輯分支）
3. 在 worktree 的 oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過（使用者 2026-12-14；CI 仍為最終判定）
4. commit 訊息必含 Task ID（SA-058）
5. python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-058 --title "<摘要>" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-058-merge-platform.md；不直接執行 gh、不 prompt platform）
6. swe 不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main）

## 驗收條件

- `--no-chrome` 選項可被 clap 解析
- `--chrome --no-chrome` 同時指定時，--no-chrome 優先
- 指定 `--no-chrome` 時不啟動 Chrome 瀏覽器介面
- 未指定選項時保持原有行為

## 注意

- 本機不編譯（build／test 由 GitHub Actions 判定，但本機先跑 cargo check 與 cargo test 通過後再 commit）
- PR 與 main 衝突時，推進器會通知 swe 在原分支處理
- 不派 swe-ommd；實作由 moda swe 執行

**派工完成：** 2026-12-15 lead —— SA-058 已派至 swe-20261371，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261371，tab wD:t13W，pane wD:p15C。

**已合入：** PR #151 f593374fcf9b1b4ab43d17f459875bcb653ad675（pr_merge.py）
