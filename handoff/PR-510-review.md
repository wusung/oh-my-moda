**Task ID:** PR-510-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-203 的 PR #510（swe 分支 `SA-203-swe-20261996`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7bb5cc3c376da16d33991c45728ea10326001a30
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-510/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-203 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-510/PR.diff | 515／68 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-510/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-510/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7bb5cc3c376da16d33991c45728ea10326001a30`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-510-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7bb5cc3c376da16d33991c45728ea10326001a30
**Review：** PASS

SA-203 改動與 REQ-203 的 AC-203-02／03／04、FR-203-05、OQ-2 對得上。/plan 會真的切換模式：agent.rs 與 slash_commands.rs 兩層暫時 agent 都改成共用 session 的 plan_mode，permission_gate、should_show_permission_notification 與 /permission-mode 查詢都改讀 self.plan_mode.get()。合併衝突的處理也正確，SA-117 的 accepted_program_gate 包裝和 D-066 的 scope::classify_file_edit 兩邊都保留了。狀態行用 fixed_bottom_status(mode, n)，plan 模式顯示「⏸ plan mode on」，Manual 模式維持原本的字串。plansDirectory 改成 serde rename 為 camelCase，並保留 plans_directory 別名。ExitPlanMode 經 is_plan_mode_tool 歸為 ReadOnly，不跳 y/n；審批改用新的 select_menu，可用方向鍵、數字鍵加 Enter 選擇，keep-planning 時把使用者回饋放進 tool_result。既有目錄不再 chmod，只有目錄不存在時才以 DirBuilder 0700 建立，plan 檔用 OpenOptions 以 0600 建立；唯讀目錄會讓呼叫失敗且模式不變，有測試覆蓋。沒有改到 scripts／hooks，沒有備份檔、巢狀目錄或憑證，crates/ 以外只有 swe 筆記。另有一個小問題不阻擋合併：select_menu 收到單獨的 Esc 時會等下一個位元組才回應，日後可加逾時處理。
