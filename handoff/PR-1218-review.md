**Task ID:** PR-1218-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-437 的 PR #1218（swe 分支 `SA-437-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b65bd97f4d03a11cd6b1f6e09e0a685d678cb32e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-437 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/PR.part-01.diff | 1495／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b65bd97f4d03a11cd6b1f6e09e0a685d678cb32e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1218-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b65bd97f4d03a11cd6b1f6e09e0a685d678cb32e
**Review：** PASS

審查完畢，判定合入。SA-437（PR #1218）實作 `blockReadsOutsideWorkingDirectories` 對 Bash 讀取的圍欄：新增 `config/permission/read_block` 模組（judge/structure/words/commands/programs 與對應單元測試）判定命令是否讀取工作目錄外路徑或屬無法靜態解析的寫法；`loop_/block_gate.rs::apply_read_block` 掛在 `loop_/tool_permission.rs::gate_sync` 之後，命中時轉為需詢問，`-p`／headless／plan 模式與 `dontAsk`/`denyInsteadOfPrompting` 直接拒絕；allow 規則與任何權限模式（含 bypassPermissions）均不得穿透；`PreToolUse` hook 的 allow 不放行，僅使用者回答／`PermissionRequest` hook／`--permission-prompt-tool` 可核准；目錄外的 Read 工具讀取不觸發 `PermissionRequest` hook。文件方面，`docs/usage.md` 補充 `blockReads` 下的 Bash 命令說明，`docs/notes/swe/SA-437.md` 寫入結果／根因／教訓。

同時修正 d172 回歸：`permission/readonly.rs::check` 新增 `mode` 參數、`Place.plan_mode`；`permission/readonly/files.rs::path` 僅在 `block_reads || !plan_mode` 時強制「路徑必須在工作目錄內」；`protected_paths.rs` 傳 `self.plan_mode.get()`，`allow.rs::is_read_only` 傳 `PermissionMode::Manual`。因此 Manual/d172 預設模式下 `cat ../secret.txt`、`cat ~nobody/x`、`ls -R ... ..`、`grep -r ... ..` 等讀取工作目錄外的命令回到拒絕；plan 模式下 `blockReads` 未開時可放行外部讀取；`blockReads` 開啟時各模式皆強制邊界，與 FR-172-18 向後相容紅線一致。

驗收條件全符合：sa437_ 整合測試 14/14、d172_readonly_bash 10/10、d172_readonly_fuzz 12/12、block_gate 單元測試 7/7，oh-my-moda-config 與 oh-my-moda-agent `cargo check --tests` 通過；本輪 GitHub quick-test 亦全綠。25 個改動檔皆與 SA-437 相關，無與任務無關的改動、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更；docs/usage.md:4942 的 private-key 為既有內容，非本 PR 引入，不列為問題。

**備註：**
- `require_ask` 對 `HookAsk`／`AutoAsk` 結果不附讀取封鎖 KEY（僅保留原決策，命令仍會被詢問而不會靜默放行），屬設計取捨，非缺陷。
- `Why::Outside` 訊息不帶被拒路徑，符合 REQ-172 SA-437 小節已裁決的訊息格式，非缺陷。
- 沙箱互動以 `unsandboxed_gate::labelled` 標記：沙箱能實際擋工作目錄外讀取時才交沙箱，否則仍詢問／拒絕，符合 PM 對 REQ-172 SA-437 小節的裁決；沙箱本身是否擋讀未由本 PR 測試，屬已知限制（usage.md 已列「不分析腳本檔內容」等限制）。
