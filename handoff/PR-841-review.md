**Task ID:** PR-841-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-287 的 PR #841（swe 分支 `D-287-swe-20262453`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cccd8b9121ad7b730dc2d925bf354224b99bb678
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-287 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-287-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/PR.diff | 134／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cccd8b9121ad7b730dc2d925bf354224b99bb678`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-841-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cccd8b9121ad7b730dc2d925bf354224b99bb678
**Review：** FAIL

- D-287｜實作缺陷｜未達 D-287-lead.md 裁決 A 第 3、5 條（「測試各自指向 tempdir」「不得以任何方式觸碰真實家目錄」）：只有 `tests/sa314_support/mod.rs` 設定 `OMMD_TEST_REGISTRY_ROOT`；`tests/d141_sandbox_settings.rs:163-183` 與 `tests/sa317_managed_sandbox.rs:99-115` 只把 `HOME` 指向 tempdir。重現：有 bwrap／socat、外層未設該變數時跑 `cargo test --workspace`（例如 `object_sections_merge_and_deny_read_applies`、`managed_enabled_keeps_user_deny_read`）→ 沙箱命令經 `bwrap.rs:146-151` 呼叫 `registry::dir()` → 取 passwd 家目錄 → 對真實 `~/.local/state/ommd/sandbox` 執行 `make_reachable`、`Registry::open`、`recover`（可能改動使用者真實會話遺留的登記與連結）。修正前這些測試用的是 tempdir HOME。

修正方向：所有會啟動沙箱的測試 harness 都把 `OMMD_TEST_REGISTRY_ROOT` 指向自己的 tempdir（上述兩支；另逐一盤點 `d196_hook_safety.rs`、`d235_worktree_state.rs` 等以 `HOME` 隔離的測試）。驗證時外層不要設該變數。PR 說明的實測是在外層設 `OMMD_TEST_REGISTRY_ROOT=<tmp>` 下執行，沒有 `env_clear` 的子行程會繼承它，因此測不出這個缺口；登記目錄 mtime 不變也不能證明未存取（`lock` 已存在且沒有連結要登記時，目錄內容不變）。

**備註：**
- `passwd_home()` 依裁決只用 `getpwuid_r`：uid 不在 passwd（例如容器以任意 uid 執行）或 passwd 家目錄不可寫時，即使 `HOME` 可用，沙箱命令也會失敗；原本可用。建議 lead 確認是否接受。
- 升級前寫在 `$HOME`（與 passwd 家目錄不同者）下的登記不會遷移，新版讀不到，其中未還原的連結不會被處理。
- `current()` 讀取登記失敗時 fail-open 屬既存問題，PR 已列出並另登錄 defect。
- 本次為靜態審查，未執行任何測試；正式建置的登記位置改動本身未發現缺陷。
