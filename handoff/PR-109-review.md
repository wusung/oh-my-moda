**Task ID:** PR-109-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-173 的 PR #109（swe 分支 `SA-173-swe-20261303`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f0427c7846e41003c119b4fdcc783c3d0229d544
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-173 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/PR.diff | 263／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-109/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f0427c7846e41003c119b4fdcc783c3d0229d544`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-109-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f0427c7846e41003c119b4fdcc783c3d0229d544
**Review：** FAIL
- SA-173｜實作缺陷｜oh-my-moda-agent/src/slash_commands.rs `handle_permissions`（`impl SkillManager`）引用 `self.settings.disable_bypass_gate` / `self.settings.disable_auto_gate`，但 `SkillManager` 僅有 `loaded_skills`、`config` 欄位，並無 `settings`（設定在 `Agent`，須經 `self.agent.lock()` 取得，參見 slash_commands.rs:559），`cargo build` 在 crates/ 失敗——與 PR #109 原先要修正的 CI 失敗（編譯錯誤）同款缺陷，閘門狀態顯示必須從 Agent 設定讀取才能編譯通過。另 AC-173-05 規定歧義值（如 `true`）的警告須含該值，實作僅輸出「閘門鍵值非 "disable" 亦非 false，視為啟用（fail-closed）：<路徑>」，未帶入實際值，與驗收條件文字不符，併同修正。

查核摘要：0d6da7be（閘門實作）、c0f6ba4b（serde 重命名 `disableBypassPermissionsMode`/`disableAutoMode` ＋ CLI `--permission-prompts auto` 覆寫後重新套用閘門）、f0427c78（補 `use crate::permission_gate;`）已將先前 review 列出的兩個缺陷修齊；`permission_gate` 模組與 `apply_gate`/`apply_gates_to_settings` 依 REQ-173 在 `decide()` 之前評估 managed ∪ file 層（any-true-wins、歧義 fail-closed、fallback Manual），`warning_lines()` 輸出 `warning: permission-mode-gate key=... source=... requested=... fallback=Manual`，`/permissions` 追加閘門狀態；loop_.rs 與 setup.rs 均於決定模式前套用閘門，向下相容（未設閘門鍵＝零變更）。唯上述 slash_commands.rs 編譯錯誤與 AC-173-05 警告文字兩項尚未符合，故判 FAIL，退回原分支修正後重推重審。
