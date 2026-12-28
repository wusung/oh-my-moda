**Task ID:** D-071（REGRESS-e88564be6 回歸失敗，產品缺陷，REL_CAP 排隊中）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-071（排隊，REL_CAP=2 已滿，待名額釋出後派工）
**Background:** 部署 e88564be6 後 D-071 回歸失敗（FAIL 4b）。舊格式且 exe 相符的會話未被終止：old format session 與 sleep 程序皆未收到終止訊號。產品缺陷，但本輪 REL_CAP=2 已由 D-086、D-122 佔滿，此單排隊等候名額釋出。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-071`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-071.sh`：驗收腳本（session stop／respawn 行程終止測試）
- `oh-my-moda/src/`：session 監督／行程終止邏輯（pid_start、killpg、舊格式 session 處理）
- `oh-my-moda/crates/`：session 相關 crate
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-071 段落，確認失敗項目（FAIL 4b）。
3. 等 REL_CAP 名額釋出（D-086 或 D-122 完成），再從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-071`。
4. 調查 session stop／respawn 行程終止邏輯，修正舊格式且 exe 相符的會話未被終止的問題。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-071: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-071` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。D-187 起 ommd 為 non-dumpable，腳本用新版行程模擬舊紀錄，讀不到 exe；這個情境實際不存在（見 `commands/background/identity.rs` 開頭說明）。略過該設定後 11/11 PASS。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
