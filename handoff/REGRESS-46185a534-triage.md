**Task ID:** REGRESS-46185a534（驗收回歸：已驗收功能在部署 46185a534 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 46185a534（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-66aa1e4f3.md 中為 PASS 或未列）：D-071 D-079 D-086 D-100 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-088 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-46185a534.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-46185a534-<swe>` 會自動 cherry-pick 到部署 46185a534 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**派工：** 新增產品回歸 D-071、D-100、SA-082、SA-088，以及 SA-088 的重現，全部指向 D-187 系列 commit（`66aa1e4f3..46185a534`）→ 派 `rel-swe-20262471`。交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-46185a534-rel-swe-20262471.md`；worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471`（分支 `REGRESS-46185a534-rel-swe-20262471`，由 main 4bd723dce 開）；tab `rel-swe-20262471`（`wD:p3DK`）已派。

**其餘項目：** D-079、D-086、D-122、D-123、D-137、SA-013、SA-092、SA-212、SA-242、MAIN-CI-fail-cd682be20296 為前幾份報告已裁決的腳本問題（版本閘、版號格式、依 tag 查 CI、參數順序、協議），交 qa。D-116 為 D-256 的 PATH 前綴所致，交 qa（見 `REGRESS-66aa1e4f3-triage.md`）。

### 證據

- 重跑（binary `0.0.0-main.g46185a534`，`/home/ubuntu/.cargo/bin/ommd`）：
  - D-071：`PASS=10 FAIL=1`，FAIL 4b 仍在。
  - D-100：`PASS=18 FAIL=4`，f1a–f1c 仍在。
  - SA-088：`PASS=8 FAIL=4`，FAIL 1、3a、3b 仍在。
  - SA-082：重跑無輸出，無法判定；報告 FAIL 2、3a、5a，已交 swe 重跑確認。
- 相關 commit：`a9ccc9d76`、`082b940c5`、`4dd141cb8`、`5496480fe`、`4ece45efe`、`33e833c50`。
  - `oh-my-moda/crates/oh-my-moda-cli/src/proc_privacy.rs`：`PR_SET_DUMPABLE=0`。
  - `oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs`：每次執行寫登記檔到 `$HOME/.local/state/oh-my-moda/active/<pid>`。
- 實測：`HOME` 假目錄中跑 `ommd import codex --dry-run` 後，`find` 只剩 `.codex/config.toml`，登記檔已隨 exit 刪除；SA-088 的快照差異原因尚未定位。
- `strace` 可附加到 `ommd --version`（rel-triage 實測）；執行中行程的情形未測。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 產品（D-187 系列，待 swe 定位） | D-071、D-100、SA-082、SA-088 | 派 rel-swe-20262471 |
| 腳本（D-256 PATH 前綴） | D-116 | 交 qa |
| 腳本（版本閘／格式／協議／依 tag 查 CI） | D-079 D-086 D-122 D-123 D-137 SA-013 SA-092 SA-212 SA-242 MAIN-CI-fail-cd682be20296 | 交 qa |

### 阻擋

- 無。qa 分頁 `wD:p3AS` 仍 blocked（D-124），腳本過期清單待 qa 可接單時再派。
- 注意：D-187 的 `proc_privacy` 是安全功能（`proc_privacy.rs` 模組說明：不讓同一使用者的其他行程讀取 ommd 的環境變數）；REQ 出處未核對。swe 不得以停用它來讓驗收通過；若需調整，Reply 列出選項交 rel-triage 裁決。

### 進展（rel-triage，2026-12-26 14:15，工作稽核催辦）

- **swe 狀態：** `rel-swe-20262471` 仍在工作，不是停滯。worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-46185a534-rel-swe-20262471` 有未提交改動（`git status` 核對）：
  - `oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs`（+44/-6）：登記目錄若由本行程建立且結束時為空，則一併刪除（`missing_dirs`／`remove_created_dirs`，於 `unlink_entry` 呼叫）。
  - `active_registry/tests.rs`（+25）、`tests/d187_registry_dirs.rs`（+19/-1）：新增單元與整合測試。
  - `tests/sa104_background_flow.rs`（+3/-1）：目錄「不存在或為空皆可」，改寫舊的「目錄保留」斷言。
- **swe 進行中：** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 重跑中（pane `wD:p3DK` 顯示）。第一輪唯一失敗為 `sa104_background_flow::the_supervisor_registers_its_working_directory`，已改斷言。尚未 commit，未開 PR。
- **rel-triage 判讀（未驗證）：**
  1. 上述改動只處理登記目錄殘留（`SA-088` 的一個假設）。`D-071`、`D-100`、`SA-082` 尚無對應變更；swe 須逐項貼重跑結果。
  2. `sa104` 斷言改寫屬「行為變更後的測試更新」，需確認新行為符合 D-187 規格（目錄是否應在結束時刪除）。swe 須在 Reply 引用規格出處。
  3. SA-088 的快照只比對檔案（`snap` 不含目錄），空目錄殘留是否能造成 `檔案快照相同=False` 未證實。swe 須用 SA-088 重跑證明。
- **請 swe 回寫（原交接單 `REGRESS-46185a534-rel-swe-20262471.md` 的 Reply）：** 四項的重跑結果、根因與 commit 或 PR 號、cargo 摘要。
- 本單結案前不派其他 swe；超過門檻 2 倍仍無 commit 時交 coordinator。

### 裁決與派出（rel-triage，2026-12-26 15:17）

- **swe 提問：** `rel-swe-20262471` 回報完整 workspace `cargo test` 因 `d149_prompt_typeahead::typed_ahead_yes_never_answers_permission_prompt` 兩次失敗（單獨 3/3 PASS），請求裁決：(1) 基準驗證，或 (2) 放寬 d149 時序等待。
- **裁決：** 不放寬 d149（不採方案 2）；不以基準完整測試作前置（不採方案 1）。d149 與登記目錄改動無關；build／test 最終判定交 CI；本地相關範圍 `active_registry`、`d187_registry_dirs`、`sa104_background_flow` 須通過。理由與步驟寫在 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-46185a534-rel-swe-20262471-decision.md`。
- **派出：** 已送 `請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-46185a534-rel-swe-20262471-decision.md` 至 pane `wD:p3DK`。
- **未完成項（須 swe 回寫）：** D-071、D-100、SA-082 尚無對應改動，須判定根因或明寫未定。SA-088 是否由目前改動解決，須以重跑證明。
- **結案條件：** 4 項各有判定與 commit／PR 號，或明寫未定根因與已排除項目。
