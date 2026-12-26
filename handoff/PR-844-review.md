**Task ID:** PR-844-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-220 的 PR #844（swe 分支 `D-220-swe-20262457`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b864fec74dbf3b462e126597fd494f4b34eb464b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-02.diff | 2373／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b864fec74dbf3b462e126597fd494f4b34eb464b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b864fec74dbf3b462e126597fd494f4b34eb464b
**Review：** PASS

已讀完三段 diff，並對照 REQ-153 的 FR-153-33～38 與 AC-153-20～27。未發現可重現、且由本 PR 引入的缺陷。這是靜態審查，未執行任何測試或命令；build／test／lint 由腳本另外判定。技能的 `allowed-tools` 與 `autoAllowBashIfSandboxed` 依 PR 說明尚未實作，對應的 AC 部分未驗證。

**備註：**
- 既存問題（推讀程式，未實測）：`protected/inline.rs` 的 `find` 起點解析只略過 `-H`、`-L`、`-P`。`find -O3 ~ -exec sh -c 'rm -rf "$1"' _ {} \;`（`-D`、`--` 同理）會把起點當成 `.`，不判為關鍵路徑。`docs/usage.md` 寫「起點是家目錄時 `rm -rf "$1"` 也算」，建議另立任務補上這些全域選項。
- 效能風險（推測，未量測）：`protected/found.rs` 的 `Found::commands` 在呼叫 `take` 扣預算之前，就為每個起點建好 `contents`。大量起點加上大量含 `{}` 的 `-exec`，耗時接近兩者乘積，預算用盡後仍照做。`d194_expansion_limits.rs` 的「× starts」案例不含 `{}`，沒有涵蓋。
- `allow.rs` 的 `may_link` 只認去前綴後的 `mv`、`ln`、帶選項的 `cp`。由規則放行的其他建連結方式（例如 `tar x`、`git mv`，或不在 allow 前綴清單的包裝指令），之後的檔案命令在 acceptEdits 仍會放行。
- `docs/usage.md`「`tee` 寫入的檔案，與 `>` 相同」不精確：default 模式下，工作目錄內的 `tee` 有 Bash 規則就放行，`>` 仍需 `Edit` 規則。行為符合 AC-153-21，只是文字需要修正。
