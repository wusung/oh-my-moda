**Task ID:** D-100（REGRESS-e88564be6 回歸失敗，產品缺陷，REL_CAP 排隊中）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-100（排隊，REL_CAP=2 已滿，待名額釋出後派工）
**Background:** 部署 e88564be6 後 D-100 回歸失敗（FAIL f1a–f1d）。managed 層僅給 api_key 未給 endpoint 時，仍嘗試連線而不退回 file 端點（連線目標皆為「無連線：connection error · retrying」，不得連 file 端點＝stub）。產品缺陷，但本輪 REL_CAP=2 已由 D-086、D-122 佔滿，此單排隊等候名額釋出。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-100`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-100.sh`：驗收腳本（managed 層 model 端點路由測試）
- `oh-my-moda/src/`：managed 層 model 設定解析與端點路由邏輯
- `oh-my-moda/crates/`：model provider 相關 crate
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-100 段落，確認失敗項目（FAIL f1a–f1d）。
3. 等 REL_CAP 名額釋出（D-086 或 D-122 完成），再從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-100`。
4. 調查 managed 層 model 設定解析與端點路由邏輯，修正僅給 api_key 未給 endpoint 時應退回 file 端點而不嘗試連線。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-100: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-100` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。D-187 起 strace 讀不到連線位址，腳本誤判為無連線。略過該設定後 22/22 PASS，沒有連到 file 端點。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
