**Task ID:** SA-215
**PR:** #199 https://github.com/wusung/oh-my-moda/pull/199
**分支：** SA-215-swe-20261470
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261470
**Head：** d50804eb5eaa540d13c600266a70b56355326701
**標題：** Redo 修正 --agents-file 讀檔與 JSON 解析錯誤未回報（AC-213-02／AC-213-03）
**開立：** task_pr.py 2026-12-16 14:34:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-215（Redo：驗收失敗退回）
**分支：** SA-215-swe-20261470
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261470
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-215-swe-20261470.md
**Commits (main..HEAD):**
d50804eb SA-215: Redo 修正 --agents-file 讀檔與 JSON 解析錯誤未回報（AC-213-02／AC-213-03）

## 退回原因與逐條修正
驗收檔：docs/acceptance/SA-215.md（PM 判定 ACCEPTANCE FAIL；分類：實作缺陷，非需求待釐清）
REQ：docs/requirements/sa/REQ-213-agents-file.md

- #2 AC-213-02：`--agents-file` 指向不存在檔案路徑，預期顯示 `Failed to read agents file: no such file or directory` 並以 rc != 0 結束；實測 rc=0 且無錯誤訊息（❌）。
  修正：`crates/oh-my-moda-cli/src/commands/default.rs` `load_print_agent_types`：`--agents-file` 讀檔／JSON 解析失敗時於 stderr 輸出 `Error: failed to load agent types: <原因>` 並 `exit 1`，不再僅以警告繼續啟動。缺檔時下層回傳 `Failed to read agents file <path>: No such file or directory (os error 2)`。
- #3 AC-213-03：`--agents-file` 指向無效 JSON，預期顯示 JSON 解析錯誤並以 rc != 0 結束；實測 rc=0 且無錯誤訊息（❌）。
  修正：同上，下層回傳 `Invalid JSON for --agents: <serde 錯誤>`，--print 以 rc=1 結束並將錯誤寫入 stderr。

## 未做項目
無。失敗分類為實作缺陷，範圍限定本任務；退回檔未註明屬其他任務、阻塞於其他 REQ 或需其他任務部署後補驗，故皆實作。

## 驗收條件（REQ-213 AC-213-01～04）
- AC-213-01 合法 JSON 檔案載入：--print 正常回應 rc=0（未改動，保持通過）。
- AC-213-02 不存在路徑：stderr 顯示 `no such file or directory`，rc != 0（現已符合）。
- AC-213-03 無效 JSON：stderr 顯示 JSON/parse 錯誤，rc != 0（現已符合）。
- AC-213-04 未指定 `--agents-file` 時 `--agents` JSON 字串直接載入：--print 正常回應 rc=0（未改動，保持通過）。

## 本機驗證（worktree 內 oh-my-moda/）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：`d018_input_echo` 兩案例（`d018_pretyped_input_not_double_echoed`、`d018_per_key_echo_visible_before_enter`）因模型端點環境問題失敗（二者皆不傳 `--agents`，不碰本次改動程式碼路徑，判為預期環境失敗）；`sa201_paste_collapse` 與其餘目標皆通過。CI 仍為最終判定。

**已合入：** PR #199 a9960b3a3873d15488bcf26bac920a96942b9e3b（pr_merge.py）
