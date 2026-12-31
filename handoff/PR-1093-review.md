**Task ID:** PR-1093-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-394 的 PR #1093（swe 分支 `SA-394-swe-20262766`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 898672b661086d8dee1f631982abe166ef9bf61a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-394 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-394-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/PR.diff | 232／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1093/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `898672b661086d8dee1f631982abe166ef9bf61a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1093-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 898672b661086d8dee1f631982abe166ef9bf61a
**Review：** PASS

判定摘要：SA-394（PR #1093）將代理定義 `hooks.Stop` 由「只警告、不執行」改為在該子代理結束時以 `SubagentStop` 執行，符合 REQ-332 H3、FR-332-21 與 AC-332-20／21／22。`agent_hooks.rs` 不再捨棄 `Stop` 亦不發「目前不會執行」警告；`hook.rs matching_hooks` 讓 `SubagentStop` 事件比對到代理定義的 `Stop`，且 `matcher` 對 `Stop` 不套用（非工具事件 `applies` 回 true）。既有 `loop_/stop_hook.rs` 以 `agent.is_some()` 區分事件名稱（`--agent` 主會話維持 `Stop`、輸入無 `agent_id`），連續擋下上限 `DEFAULT_CAP = 8` 與主會話 `Stop` 共用，結束碼 2 使子代理繼續，原因僅傳給子代理。新增 `sa394_agent_stop_hook.rs` 10 項測試（執行為 SubagentStop／event 與 agent_id 欄位、主會話請求不帶原因、exit 2 繼續、8 次上限後結束、其他代理不受影響、主會話維持 Stop、設定檔 Stop 不對子代理執行、disableAllHooks／allowManagedHooksOnly／資料夾信任皆適用），刪除舊行為測試 `sa392_stop_hooks_only_warn`，sa392/sa346 共用測試工具改為 pub(crate) 複用；文件新增 docs/notes/swe/SA-394.md，docs/usage.md 同步 `Stop` 行為與不相容變更說明。

自動檢查（checks.md）皆清：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑、無憑證。CI 通過結果依 PR 說明所列 run 號；build／test／lint 由合併腳本另判，本審不重複執行。無可重現缺陷、無未達成驗收條件、無安全或資料遺失問題，判定 PASS，可供 platform 以 merge commit 併入 main。

**備註：**
- 本審 tab 僅讀，未獨立重新編譯或跑完全部測試（環境限制）；缺陷判定以 diff 與既有測試內容為依據，CI 狀態由平台腳本另判。
- docs/usage.md「最多連續繼續 8 次（之前是 2 次）」為既有內文，非本批改動；HEAD 的 `DEFAULT_CAP` 已為 8。
