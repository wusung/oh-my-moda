**Task ID:** PR-926-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-309 的 PR #926（swe 分支 `D-309-swe-20262550`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4fc0133b33b86953d2c8e1c68f42e784c48e2013
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-926/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-309 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-309-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-926/PR.diff | 329／43 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-926/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-926/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4fc0133b33b86953d2c8e1c68f42e784c48e2013`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-926-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4fc0133b33b86953d2c8e1c68f42e784c48e2013
**Review：** PASS

已讀完 checks.md、files.txt、D-309-merge-platform.md 與 PR.diff 全文（含 reset.rs、settings.rs、inspect.rs、兩支測試檔、usage.md、D-309.md）。未發現 REQ 編號（僅引用 FR-067／AC-067，與 D-309 派工單一致），故步驟 2 的 REQ Grep 條件未觸發。改動皆圍繞 `auto-mode reset` 寫檔安全：權限以 #[cfg(unix)] 在暫存檔建立時即鎖定與原檔相同 mode（不先寫再 chmod）；符號連結寫入 canonicalize 後的實際檔案、連結本身保留且暫存檔置於實際檔案目錄；YAML 含 autoMode 且於字串值外偵測到 `#` 註解時，全數擋下寫入並非零結束碼；字串值內的 `#` 不視為註解；Phase 1 先讀取並檢查所有檔案，任何一檔不能處理時全部不改，再進 Phase 2 寫入；`--settings` 指向使用者層檔案時視為重置目標、移除其 autoMode 且不再印「仍然有效」，managed 與非使用者層 `--settings` 不動；使用者層候選清單複用 inspect::candidate_settings_paths（已 pub 並重新匯出），reset.rs 未另寫一份。docs/usage.md 已依實際行為更新；docs/notes/swe/D-309.md 已寫入。T1–T8 與既有 D-192 測試作者貼出全部 ok（17 passed, 0 failed）；cargo check --workspace --tests 與 module_lint.py 作者貼出 OK，基準未調高；workspace 測試僅剩 main 既有 4 項失敗（d089_thinking、doctor、d106_default_retry、d115_redirect_key_guard），與本任務無關。自動檢查：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證、無資源類／策略面路徑。判定 PASS。

**備註：**
- `candidate_settings_paths` 的 `user` layer 標籤（inspect.rs:30-64）與 reset.rs 過濾條件 `layer == "user"` 一致；`--settings` 指向非使用者層路徑時不列入重置目標，其規則仍視為「仍然有效」。
- 寫入階段輸出「已從使用者設定檔移除 autoMode 區段，auto mode 重置為預設。」包含 T5 所斷言的「移除 autoMode」，且不再印「仍然有效」。
- 推測性風險（不列入 FAIL）：測試輔助 `set_mode`／`file_mode`（d192_auto_mode_reset.rs）使用 `std::os::unix::fs::PermissionsExt`，未加 #[cfg(unix)]，Windows 下 `cargo test --workspace --tests` 可能編譯失敗；本環境無 Windows 可重現，產品程式碼已符合 #[cfg(unix)] 規範。
- `yaml_has_comment` 為啟發式偵測（`#` 須在行首或空白後，且不在字串內），例如流式寫法中 `#` 前無空白將不被視為註解；屬已知設計取捨。
