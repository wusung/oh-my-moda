**Task ID:** PR-109-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-173 的 PR #109（swe 分支 `SA-173-swe-20261303`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c0f6ba4b3f4aff20edbde82e2a2770905c2efa91
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-173 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/PR.diff | 256／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c0f6ba4b3f4aff20edbde82e2a2770905c2efa91`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-109-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c0f6ba4b3f4aff20edbde82e2a2770905c2efa91
**Review：** PASS

本 PR 僅圍繞 REQ-173 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門，無與任務無關改動，未碰 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、巢狀重複目錄或憑證；docs/notes/swe/SA-173.md 為與任務相關的 swe 開發筆記。

先前 review FAIL 的兩個實作缺陷已修正：(1) settings.rs 三個閘門欄位補上 #[serde(rename = "…")] 與 #[serde(default)]（permissions.disableBypassPermissionsMode、頂層 disableAutoMode、permissions.disableAutoMode），camelCase 設定鍵不再被 serde 靜默忽略；(2) setup.rs load_settings 在 --permission-prompts auto 覆寫後重新套用 permission_gate::apply_gate 並回寫 mode/prompts，CLI 旗標不得繞過 bypass／auto 閘門。

新增 permission_gate.rs：GateValue 反序列化（"disable"→啟用，false/缺席→不啟用，其他一切→Ambiguous fail-closed 並發警告）；eval_gate 對 managed ∪ file 層 any-true-wins，false／不設不解除他層的 disable；apply_gate 在 decide() 之前將 BypassPermissions→Manual、Auto→Manual、bypass 閘門時將 prompts: auto 改為 User（FR-173-13／FR-173-05(b)）；apply_gates_to_settings 寫回 GateState 並依 FR-173-09 輸出單行機讀 stderr 警告（key / source / requested / fallback=Manual），不進 stdout 與 transcript。loop_.rs 決策矩陣前呼叫 apply_gate；slash_commands.rs /permissions 追加兩閘門狀態行（啟用時含鍵名與來源，未啟用明示）。

與 AC-173-01～13 對齊：跨層 any-true-wins、閘門互相獨立、歧義值 fail-closed、deny 規則不變、fallback 固定 Manual、警告僅 stderr（json stdout 不受汙染）、零模型／網路／檔案寫入副作用、未設閘門鍵時向後相容（無新警告輸出；編譯／測試由 CI 判定）。建議觀察（非缺陷，不阻合併）：歧義值警告為中文固定文字且不回寫值本身，AC-173-05「警告含 true」字面解讀若需回寫值，留待 Lead 或測試裁決。
