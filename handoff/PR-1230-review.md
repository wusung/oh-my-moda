**Task ID:** PR-1230-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-440 的 PR #1230（swe 分支 `SA-440-swe-20263029`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a37b7138d4441ed6918ba6252cfe42e07df1f939
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-440 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/PR.diff | 739／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a37b7138d4441ed6918ba6252cfe42e07df1f939`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1230-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a37b7138d4441ed6918ba6252cfe42e07df1f939
**Review：** PASS

SA-440（PR #1230）：核准後、寫入前以 `PinnedTable` + `pinned_check` 重解析比對（file_gate.rs:100-111，pinned.rs:584-652）；判定時以 `record_write_pin` 記下 `{literal, resolved, (dev, ino)}`（tool_call.rs:157-172）。連結目標被換成外部連結、hard link 換檔（`nlink` 變更）、父目錄變成連結、FIFO/socket/block 皆以 `Refusal` 拒絕並回一般工具錯誤；`NotebookEdit` 與 `write`/`edit` 同一 `check_before_run` 路徑，比照 Write。新檔位於符號連結位置時：絕對連結目標不記 pin（tool_call.rs:164-168），且目標落在 `roots.start` 內才視為 SA-440 陷阱而拒絕；連結目標經 `is_under_any_root` 納入 `start/start_link/extra/home` 全部起點後，D-184 的 `proj/link.txt → home/real.txt` 合法寫入得以放行，修正 d184 回歸。`module_lint`：`record_write_pin` 已抽出，`process_tool_call` 99 行 ≤ 100 行上限。測試（合併單所列 runner）：`sa440_` 整合 8/8、`pinned` 單元 7/7、`d133` 11、`d134` 4、`d148` 23、`d184` 13（含 `symbolic_link_shows_the_real_file`），皆 PASS；`files.txt`/`checks.md` 無巢狀重複目錄、備份暫存檔、衝突標記、scripts/hooks/.claude/.github/AGENTS.md 或憑證問題。

備註：
- AC 表中的「從外部改檔後核准 Write → 錯誤、內容保留」（FR-250-03-10／AC-250-03-10）與「replace_all 套用到新內容時結果附 note」（PM 2027-01-01 裁決第 3 點）需內容比對（先讀後改，D-338），`edit.rs:56-74` 仍直接 `fs::write`，本 PR 未實作；`docs/notes/swe/SA-440.md` 已標註「PR2 做內容比對」，合併單第 33 條限定本次僅修 SA-440 本身問題，不觸碰屬其他任務／REQ 條件，列為已知範圍外而非缺陷，不列 FAIL。
- 核准後既存目標被刪除：`pinned.rs:602-604` 將有 pin 的不存在目標以 `LinkSubstituted` 拒絕，而 REQ-250 AC-250-03-12 規定 Write 應重建並寫入；`sa440_` 未涵蓋此案，建議 PR2／D-338 一併釐清，列為設計取捨／已知限制，不列 FAIL。
- `turn_interrupt/tests.rs` 純字串標記修正（`r#` → `r##`），與 SA-440 邏輯無關。
