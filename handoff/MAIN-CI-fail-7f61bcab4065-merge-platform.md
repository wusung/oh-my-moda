**Task ID:** MAIN-CI-fail-7f61bcab4065
**PR:** #543 https://github.com/wusung/oh-my-moda/pull/543
**分支：** MAIN-CI-fail-7f61bcab4065-swe-20262087
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-7f61bcab4065-swe-20262087
**Head：** c865b9327ed226391954ee9844c792a12914a3cb
**標題：** 修正 instance::test_logs_instance_fake_herdr CI 失敗
**開立：** task_pr.py 2026-12-21 03:37:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-CI-fail-7f61bcab4065
分支: MAIN-CI-fail-7f61bcab4065-swe-20262087
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-7f61bcab4065-swe-20262087/oh-my-moda

本次修正與原因：
- 根因：install_fake_herdr() 以 env::set_var("OMMD_HERDR_CMD") 安裝假 herdr 路徑，herdr_cmd() 再以 env::var() 讀取；cargo 測試預設多執行緒並行，set_var 與 var 跨執行緒無同步（Rust std 認定為未定義行為），CI 上會讀到錯誤/空路徑，導致 Command::new 失敗並被 expect panic，使 test_logs_instance_fake_herdr 偶發性失敗。
- 修正：crates/oh-my-moda-cli/tests/instance.rs 與 crates/oh-my-moda-cli/src/instance/tests.rs 各加靜態 Mutex (FAKE_HERDR_LOCK)，每個測試在「安裝假 herdr -> 呼叫 instance 函式」整段持鎖，串行化 set_var 與 var；未改公開 API，未動 .github/ 與 scripts/。

git log --oneline main..HEAD:
c865b9327 MAIN-CI-fail-7f61bcab4065: 修正 instance::test_logs_instance_fake_herdr CI 失敗

驗收條件：
- cargo test -p oh-my-moda-cli --test instance --no-fail-fast 通過（含 test_logs_instance_fake_herdr；本機重複 30 次，--test-threads=8 全綠）
- cargo check --workspace --tests 通過
- cargo test --workspace --no-fail-fast：除 oh-my-moda-agent auth 與 oh-my-moda-cli auth_status 測試外全綠；這兩組失敗與本次改動無關（均未觸碰 oh-my-moda-agent 或 auth_status.rs），為主線既有環境/預設差異（OMMD_AUTH_TOKEN vs OMMD_API_KEY、憑證儲存斷言），屬其他任務，不實作。

**已合入：** PR #543 2f581ee12a05f3cfe04d685896ce6abf66cecfdf（pr_merge.py）
