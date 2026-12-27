**Task ID:** D-305（合入後的狀態更新，另登錄測試缺陷）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** D-305 的 PR #897 已合入 main（`5fcaff0eb`，2026-12-27 16:41），部署版 `4fd711993` 已包含。這項只改測試結構，沒有使用者看得到的行為。

**lead 核對的證據：**
| 驗收 | 結果 |
|---|---|
| 測試數量不變 | 合併前 main 的 CI run 52082129818 與 PR 的 run 52082956389 都是 5023 passed、11 skipped，逐一比對測試名稱（去掉模組前綴）沒有差異 |
| 每個 crate 1 個測試執行檔 | CI 的測試執行檔由 342 個降到 15 個；config 多保留 1 個（`d194_expansion_limits` 要計量整個行程的記憶體，不能共用） |
| 沒有漏登記 | 每個 `tests/it/*.rs` 都登記在 `main.rs`；`module_lint.py` 會擋最上層的 `tests/*.rs` 與漏登記 |
| CI 全綠 | 必要 job 全部 success |
| target/debug 空間減少 | **lead 沒有做前後對照**，請向 swe-20262524 的單據查數字，或請 qa 量測 |

**Steps:**
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 更新 D-305 備註：PR #897 已合入、已部署，不再派 swe；是否標 Deployed 由你依上表與空間數字判定。
2. 登錄 1 項新 defect（建議 Medium，Source=defect，證據為 PR #897 說明）：本機 `cargo test --workspace` 有 3 個測試不穩，開 PR 前的完整測試會誤報失敗。登錄前先用 `rg` 查 backlog 有沒有相同項目。
   - `doctor_output_follows_format_rules`：讀到本機真實的 `~/.claude/settings.json`，HOME 沒有隔離。
   - `copies_of_the_state`：CPU 時間上限 1 秒，機器忙碌時超過。
   - `fr_315_01_color_depth_follows_the_environment`：結束列還沒印出就擷取畫面。

   驗收：HOME 隔離；改為等待條件成立，不靠固定時間；不得刪除測試、放寬斷言或加 `#[ignore]`；機器忙碌時連續 20 次通過。
3. 指定該檔絕對路徑 commit，在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-27，pm，backlog 已於 commit ae7fad422，僅改 `oh-my-moda/docs/requirements/backlog.md`）

1. **D-305**：`In Progress → Deployed`。PR #897（5fcaff0eb，2026-12-27）已合入 main，部署版 4fd711993 已包含；CI 必要 job 全綠、測試數量不變（5023 passed、11 skipped）、每個 crate 1 個測試執行檔（342→15，config 多保留 1 個 `d194_expansion_limits`）。target/debug 空間減少 lead 未做前後對照，未取得前不以此擋 Deployed。標 Deployed，不再派 swe。
2. **新 defect D-306**（Medium，Source=defect，證據 PR #897 說明）：本機 `cargo test --workspace` 有 3 個測試不穩（`doctor_output_follows_format_rules` 讀真實 `~/.claude/settings.json`、HOME 未隔離；`copies_of_the_state` CPU 上限 1 秒機器忙碌時超過；`fr_315_01_color_depth_follows_the_environment` 結束列未印出就擷取畫面）。已 `rg` 查 backlog，無相同項目，故新增。驗收：HOME 隔離；改為等待條件成立，不靠固定時間；不得刪除測試、放寬斷言或加 `#[ignore]`；機器忙碌時連續 20 次通過。
3. **Commit**：`ae7fad422`（backlog），指定 `docs/requirements/backlog.md`，未碰其他檔，帶 `Co-Authored-By` trailer。

**注意：** 本單（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-305-merged-pm.md`）及 `D-044-reverted-pm.md`、`D-098-D-192-status-pm.md` 的 Reply 已寫入，但因主 working tree 有另一角色的未 commit 修改（`oh-my-moda/tests/acceptance/SA-051.sh`，非本人編輯），`git commit` 被守護規則攔截，三個交接單檔案本身暫未能 commit，請 lead 處理。

**Done：** ae7fad422（backlog；交接單檔案本身受阻未 commit）
