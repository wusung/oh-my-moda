**Task ID:** PR-1084-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-177 的 PR #1084（swe 分支 `SA-177-swe-20262758`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d5836f1d4a19fcf9cdd5fb7f69113ee9980dabfe
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1084/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-177 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-177-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1084/PR.diff | 427／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1084/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1084/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d5836f1d4a19fcf9cdd5fb7f69113ee9980dabfe`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1084-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d5836f1d4a19fcf9cdd5fb7f69113ee9980dabfe
**Review：** PASS

SA-177（PR #1084）實作符合 REQ-177 驗收條件 AC-177-01～AC-177-12：`modelOverrides` 鍵解析（from_file/layer_merge 呼叫 `drop_invalid`；非物件、非字串、空鍵/空值略過並單條警告，上限 256 條目）、別名先展開再查對應（`apply_config` 的 `resolve_alias_str` → `Settings::wire_model`）、送出側雙站點一致用 wire ID（`anthropic.rs` messages 與 `count_tokens`；`moda.rs` generate 與 context_window）、`--model` 驗證改查 wire ID 並附 override note（`setup.rs` `validate_model_override`）、`/model` 清單與切換依 wire 可用性並以 `名稱  (→ wire)` 顯示（`model_command.rs`、`overrides.rs`）、fallback 鏈與子代理各自對應（`model_access.rs` `overrides()`）、managed 層整組勝出（`layer_merge` 的 `drop_invalid` 與 merge 鍵）、`--debug` 僅於請求站點輸出 `model=<wire> (logical=<logical>)`，預設輸出與 JSON stdout 無污染。PR 自測 sa177_ 11 項通過，且 sa365_/d330_/sa035_/sa184 迴歸與 config/model/agent `--lib` 全綠（SA-177-merge-platform.md 記載的 CI run）；未設 `modelOverrides` 時 `wire_model` 回原名，零行為變更。未改 scripts／hooks／.claude／.github／AGENTS.md，無合併衝突標記、無備份暫存檔、無憑證。

備註：
- FR-177-05(b) 規格：`/model <name>` 非端點清單也非 override 時，錯誤訊息應加 `(no override matches either)`；實作於 switch 失敗路徑印 `note: '...' is overridden to '...' by modelOverrides`（`model_command.rs:86`、`setup.rs` `print_override_note`），未加該句子。非 AC、非可重現缺陷（使用者仍能從訊息得知對應與失敗原因），CI 測試通過，故判 PASS、註記。
- FR-177-05(a) 說「端點模型原樣列出」，實作會把 wire 指向不在端點清單的端點模型從 `/model` 可選清單移除（`model_command.rs:129` `overrides::usable` 過濾；sa177 測試預期 m1→missing 時不出現 `  m1`）。為避免提供無法切換的模型，與 PR 測試一致，註記。
- docs/usage.md 已落地 OQ-5 managed 風險註記（FR-177-11）：managed `modelOverrides` 可將任意模型名導向任意後端，僅限受信任的管理者設定。
