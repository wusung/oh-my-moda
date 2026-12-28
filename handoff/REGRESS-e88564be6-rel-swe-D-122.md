**Task ID:** D-122（REGRESS-e88564be6 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-e88564be6-triage.md）
**To:** rel-swe-D-122
**Background:** 部署 e88564be6 後 D-122 回歸失敗（FAIL 1-*、2-*，全部 12 個子項）。sessionRecap/session history 從第 2 訊息起記錄不符：stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", …]，預設/on/off 及 split/chunk/chars/slow 組合皆失敗。FAIL 2-*：第 4 行 /config 輸出被歷史記錄遺漏。所有組合（default/on/off × split/chunk）均失敗。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-122`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-122.sh`：驗收腳本（session history 與 tmux PTY）
- `oh-my-moda/src/`：session history 與 sessionRecap 記錄邏輯
- `oh-my-moda/crates/`：session 相關 crate（歷史紀錄、重跑）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-e88564be6-triage.md D-122 段落，確認失敗項目（FAIL 1-*、2-*）。
3. 從 main 建立 worktree，分支命名 `REGRESS-e88564be6-rel-swe-D-122`。
4. 調查 session history 與 sessionRecap 記錄邏輯，修正從第 2 訊息起歷史記錄不符的問題（stub 應收到完整正確的歷史行，而非「歷史不符」）。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-122: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-122` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。

## Reply

**不需修：** lead 2026-12-28 重現後判定非產品缺陷，不派 swe。main 版號改為 `0.0.0-main.g<hash>`，腳本誤用舊的歷史格式比對。6 行輸入 stub 全部收到，沒有遺失；只修版號判斷後 12/12 PASS。

**Done：** 腳本修正交 qa，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e88564be6-scripts-qa.md。
