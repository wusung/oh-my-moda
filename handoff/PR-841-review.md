**Task ID:** PR-841-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-287 的 PR #841（swe 分支 `D-287-swe-20262453`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c1c1f05a80fc1123b54543a92469d04a98f0799d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-287 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-287-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/PR.diff | 145／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c1c1f05a80fc1123b54543a92469d04a98f0799d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-841-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c1c1f05a80fc1123b54543a92469d04a98f0799d
**Review：** FAIL

- D-287｜實作缺陷｜未達 D-287-lead.md 裁決 A 第 3、5 條（「測試各自指向 tempdir」「不得以任何方式觸碰真實家目錄」）：仍有啟用 sandbox 的 spawn 點未設 `OMMD_TEST_REGISTRY_ROOT`。(1) `oh-my-moda/crates/oh-my-moda-cli/tests/d235_worktree_state.rs:354-371` `l4_state_is_read_only_in_the_sandbox`（`sandbox.enabled=true` 並執行 bash）經 `tests/d114_support/mod.rs:145-159` `command()` 啟動，該處 `env_clear()` 且只設 `HOME`。(2) `tests/d196_hook_safety.rs:60-64` `sandbox_and_deny_read_apply` 經 `tests/d196_support/mod.rs:196-201` 啟動，同樣 `env_clear()` 且只設 `HOME`。重現：有 bwrap／socat 時執行這兩個測試，即使外層已設 `OMMD_TEST_REGISTRY_ROOT` 也會被 `env_clear()` 清掉 → `bwrap.rs` `Links::open()` 呼叫 `registry::dir()` 取得 passwd 家目錄 → `Registry::open` 對真實 `~/.local/state/ommd/sandbox` 建目錄、開 `lock`、讀取並可能還原既有登記；命令有可寫連結時寫入 `links.json`。改動前這兩個測試只寫 tempdir `HOME`，屬本 PR 造成的行為。修正需在兩個 `command` 建構處加上指向各自 tempdir 的 `OMMD_TEST_REGISTRY_ROOT`，並以 `env_clear`／`CARGO_BIN_EXE_ommd` 全面盤點其他 spawn 點。

其餘部分核對無缺陷：寫入端與讀取端共用 `link_registry::registry_home()`；測試 seam 只由 cli 的 dev-dependency 啟用；d141、sa317、sa314_support 三處已設 seam。本次為靜態審查，未執行測試。

**備註：**
- PR 說明以「真實登記目錄 mtime 不變、無 `links.json`」作為未觸碰的證據；開啟既有 `lock` 不改變目錄 mtime，此檢查無法偵測上述存取。
- 未啟用 sandbox 的 spawn 點在啟動時仍會經 `recover_at_startup()` 讀取真實登記（有孤兒登記時會還原）；建議在各測試 support 一併設 seam。
- `docs/notes/swe/D-287.md` 建議的盤點指令應一併涵蓋各 `*_support` 的 `command()` 與啟用 sandbox 的呼叫端。
