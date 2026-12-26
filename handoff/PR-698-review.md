**Task ID:** PR-698-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-321 的 PR #698（swe 分支 `SA-321-swe-20262307`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9446a85128cde5fb491d7a4057c91bab0b02296d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-698/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-321 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-321-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-698/PR.diff | 937／75 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-698/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-698/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9446a85128cde5fb491d7a4057c91bab0b02296d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-698-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9446a85128cde5fb491d7a4057c91bab0b02296d
**Review：** PASS

審查方式：讀完整份 diff、REQ-298、兩張派工單，並對照 worktree 內的相關原始碼。只讀審查，未執行測試；測試與效能數值取自 swe 的回報。

符合 FR-298-07 與 AC-298-30～33：deny、ask 任一位置符合就生效；allow 每個位置都要有規則涵蓋，可以是不同規則；`//`、`~/`、單一斜線規則會套用到連結的實際位置，相對規則不會；迴圈或無法解析的路徑在 allow 與權限模式之前就拒絕。解析重用 D-134 的 `resolve_path()`，Grep、Glob 在開檔前過濾，PreToolUse hook 執行後會重驗 deny。

與 D-135 合併後，受保護清單只有 `permission/protected/names.rs` 一份。`newly_allows_protected()` 只由 allow 的 `covers()` 呼叫，deny、ask 不受影響。規則解析的跨判定快取只取決於規則文字與清單；連結解析的快取只在單次判定或單次搜尋內使用。

不影響判定的觀察：NFR-298-03 在 68 條規則都經過連結的極端情境，三輪中有一輪中位數 1.07 ms，略超過 1 ms，其他兩輪為 0.54、0.74 ms；當時機器負載約 24～30，未在閒置機器上複測。crates/ 外的兩個檔案（`docs/usage.md`、`docs/notes/swe/SA-321.md`）都與本任務相關；未見無關改動。
