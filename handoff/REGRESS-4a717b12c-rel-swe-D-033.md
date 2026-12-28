**Task ID:** D-033（REGRESS-4a717b12c 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-4a717b12c-triage.md）
**To:** rel-swe-D-033
**Background:** 部署 4a717b12c 後 D-033 回歸失敗。FAIL 2 預期 5s 後以 read timeout 錯誤結束，實際 print rc=1 16s（read timeout）、critique rc=0 0s（立即返回，未等待）；FAIL 1 critique rc=0 耗時 0s（預期 >30s 取得 D033-SLOW-REPLY）。D-033 專驗用戶端不會在 30 秒切斷且 read_timeout 能明確失敗，現在兩者皆不符。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-4a717b12c-rel-swe-D-033`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/D-033.sh`：驗收腳本（stub 慢回應 35s，read_timeout=5s）
- `oh-my-moda/src/`：client_timeout 相關程式碼（OMMD_MODEL_READ_TIMEOUT_SECS / connect_timeout + read_timeout）
- `oh-my-moda/tests/d033_client_timeouts.rs`：單元測試（AC-4）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-4a717b12c-triage.md D-033 段落，確認失敗項目。
3. 從 main 建立 worktree，分支命名 `REGRESS-4a717b12c-rel-swe-D-033`。
4. 調查 client_timeout 邏輯（connect_timeout、read_timeout 從 OMMD_MODEL_CONNECT_TIMEOUT_SECS / OMMD_MODEL_READ_TIMEOUT_SECS 讀取，無 total timeout），修正使 read_timeout 生效且慢回應不被提前切斷。
5. 本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。
6. `git commit -m "D-033: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-033` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。
