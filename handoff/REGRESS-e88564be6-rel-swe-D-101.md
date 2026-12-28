**Task ID:** D-101（REGRESS-e88564be6 回歸失敗，產品缺陷，REL_CAP 排隊中）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-101（排隊，REL_CAP=2 已滿，待名額釋出後派工）
**Background:** 部署 e88564be6 後 D-101 回歸失敗（FAIL 4）。safe mode 與 --plugin-dir 併用時 exit=124（超時），與基準 exit=0 不符。產品缺陷，但本輪 REL_CAP=2 已由 D-086、D-122 佔滿，此單排隊等候名額釋出。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-101`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-101.sh`：驗收腳本（safe mode 與 --plugin-dir 測試）
- `oh-my-moda/src/`：safe mode 與 plugin 載入邏輯
- `oh-my-moda/crates/`：plugin 相關 crate
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-101 段落，確認失敗項目（FAIL 4）。
3. 等 REL_CAP 名額釋出（D-086 或 D-122 完成），再從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-101`。
4. 調查 safe mode 與 --plugin-dir 併用時的 exit=124 超時問題，修正為與基準 exit=0 相同。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-101: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-101` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。真實模型端點逾時（rc=124）。改用本機 stub 後 5/5 PASS。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
