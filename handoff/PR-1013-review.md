**Task ID:** PR-1013-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1013（swe 分支 `SA-346-swe-20262662`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c79e0777b71104dc0498676c17205bfc368fb0ec
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1013/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1013/PR.diff | 408／93 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1013/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1013/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c79e0777b71104dc0498676c17205bfc368fb0ec`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1013-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c79e0777b71104dc0498676c17205bfc368fb0ec
**Review：** PASS

SA-346（PR #1013，head c79e0777b71104dc0498676c17205bfc368fb0ec）：`PreToolUse` hook 的 matcher 已改為與 Claude Code 相同的規則，並與 `Interrupt` 共用 `oh-my-moda/crates/oh-my-moda-hooks/src/hook/matcher.rs` 的 `applies` 比對程式。逐項核對如下：

- 驗收條件 AC-309-01（REQ-309 FR-309-02）：matcher `Ba`、`Edit|Write` 不觸發；`Bash`、`^Ba`、`Edit, Bash`、`*`、空字串 觸發。單元測試（hook/matcher/tests.rs `tool_names_match_in_full_and_other_forms_are_regexes`）與端到端測試（sa346_matcher.rs，7 種 matcher 以 Bash 是否被擋下判斷）的比對表已完全覆蓋，與 REQ-309 matcher 規格一致。
- 啟動時對絕不會相符的名稱警告：`settings/tool_matcher.rs` 的 `unknown_tools`，經 `settings/hook_policy.rs` 僅在會執行的層輸出；外掛則由 `plugin/hooks/load.rs` 的 `unknown_tools` 輸出並附「是否為…？」建議。正規表示式不檢查；`Edit` 這類名稱本身正確、僅涵蓋範圍變小的寫法不警告，符合 FR-309-02 與 PM 裁決。
- `Interrupt` 行為不變：比對中斷來源，不套用工具別名，`applies("Interrupt", ...)` 使用精確相等；AC-109-07 的比對表（`user|system` 等執行，`us`/`User`/`session` 不執行，`[` 不執行並警告一次）已移入 hook/matcher/tests.rs。
- 既有測試已隨實作同步移動：刪除了 hook/tests.rs 的 `matcher_regex_search_semantics`、interrupt/tests.rs 的 `matcher_is_compared_with_the_source`、interrupt.rs 的 `source_matches` 與 interrupt_matcher.rs 的 `names`；已 Grep 確認 `group_applies`、`matcher_matches`、`interrupt_matcher::names`、`source_matches` 在 diff 應用後不會留下懸空引用。
- 新增內建工具同步檢查：`tool_names/tests.rs` 的 `hook_matchers_know_every_builtin_tool` 會在 BUILTIN 與 tool_matcher 的 `TOOLS` 清單不同時失敗，防止後續新增工具時遺漏 matcher 清單。
- 文件：`docs/usage.md` 增加 matcher 寫法表與 v0.12.0 升級檢查（`Edit` 不再涵蓋 `NotebookEdit`、`mcp__github` 須寫 `mcp__github__.*`）；`docs/notes/swe/SA-346.md` 記錄批次 1a 結果與 1b／1c 待做事項。repo 中不存在 CHANGELOG 檔案，行為變更已寫入 docs/usage.md。

排查項目皆未發現問題：無非任務相關的 scripts／hooks／.claude／.github／AGENTS.md 改動（load.rs 為外掛 hook 載入，與本任務相關）；無備份／暫存檔、無巢狀重複目錄、無衝突標記、無憑證；所有 .rs 均在 crates/ 下；未刪除既有行為（Interrupt／Stop 語義保留）。CI 必要規範未見違反，未以「測試可能失敗」作為 FAIL 理由（同一 head 無可用 CI 結果可供反證）。

**備註：**
- `interrupt.rs` 移除 `source_matches` 後，`use oh_my_moda_config::settings::{hook_events};` 變成未引用的匯入，編譯會出 unused-import 警告（非錯誤），建議順帶移除。
- repo 中無 CHANGELOG 檔案，FR-309-02「須寫入 changelog」已以 docs/usage.md 的升級說明替代；若平台有獨立 changelog 流程，需另行補上。
