**Task ID:** D-107
**PR:** #907 https://github.com/wusung/oh-my-moda/pull/907
**分支：** D-107-swe-20262540
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-20262540
**Head：** a638745420a77956f51a79ab9dc92aaf7518f1a4
**標題：** D-107: 將綁定後釋放埠的測試改用 127.0.0.1:1，消除偶發失敗
**開立：** task_pr.py 2026-12-27 23:15:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-107：sa012_json_error_unreachable_endpoint 偶發失敗並弄紅 main CI。

根因：測試綁定隨機 port（`:0`）後立即釋放，該 port 可能被同時執行的 mock server 取得，導致連線失敗。

修法（僅改測試，不改產品程式碼）：
- remote_control_client.rs：拒絕埠測試改用 `127.0.0.1:1`（`:0` 永不會配發埠 1，平行測試不會撞埠）。
- d123_update.rs：unreachable endpoint 測試改用 `http://127.0.0.1:1/latest`。
- d216_mode_row_api_error.rs：連線失敗測試改用埠 1。
- oh-my-moda-hooks http/tests.rs：proxy 失敗測試的 closed 埠改用常數 1。

未修改（無競態，伺服器持有 listener）：d242_key_endpoint/request_paths.rs、mcp/health/tests.rs（已用 127.0.0.1:1）、plugin_url_test.rs（已用 127.0.0.1:1）。

sa012 測試已於 main 修好，本分支只跑一次確認，不再改動。

驗收：
- cargo check --workspace --tests：通過
- 四項修改測試各 PASS
- module_lint.py：OK，baseline 未調高
- 行為無變更，不需更新 docs/usage.md

TASKPR OPEN

**已合入：** PR #907 a73fbd9ac8dbec20e5044afdf745b52b1a9b8f24（pr_merge.py）
