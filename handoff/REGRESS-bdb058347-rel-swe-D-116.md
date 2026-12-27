**Task ID:** D-116（REGRESS-bdb058347 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-bdb058347-triage.md）
**To:** rel-swe-D-116
**Background:** 部署 bdb058347 後 D-116 回歸失敗（FAIL 1：Bash 工具子程序 PATH 環境變數殘留，子程序看到 17 個變數，對照應為 0）。merge-platform D-116-merge-platform.md 顯示 PR #636 已合入 main，但 D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；d116_subprocess_env.rs 要求與產品清單完全相等，測試預期需更新。D-116 自 12-26 的 66aa1e4f3 起每輪都失敗。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-D-116`。
**相關檔案：**
- `oh-my-moda/crates/oh-my-moda-config/src/env.rs`：SENSITIVE_ENV_VARS 清單（D-113 加入 OMMD_TRUST_WORKSPACE）
- `oh-my-moda/tests/acceptance/D-116.sh`：測試預期清單（目前列 9 個，需與產品清單相等）
- `cli/tests/d116_subprocess_env.rs`：單元測試 KEYS 清單
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/D-116-verify-fail.md，找出失敗項目與建議修正點。
3. 從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-D-116`。
4. 修正測試預期清單以包含 OMMD_TRUST_WORKSPACE（或使測試與動態清單相容），確保 cargo check 與 cargo test 通過。
5. `git commit -m "D-116: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-116` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。
