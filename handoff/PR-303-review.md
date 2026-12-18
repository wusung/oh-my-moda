**Task ID:** PR-303-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-176 的 PR #303（swe 分支 `SA-176-swe-20261674`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 657b670ba9899caedbce3a45d499403df46f8c92
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-303/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-176 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-176-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-303/PR.diff | 692／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-303/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-303/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `657b670ba9899caedbce3a45d499403df46f8c92`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-303-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 657b670ba9899caedbce3a45d499403df46f8c92
**Review：** PASS

判定摘要：PR #303（SA-176-swe-20261674）實作 REQ-176 `cleanupPeriodDays`，驗收條件 AC-176-01 至 AC-176-13 均有對應測試並覆蓋；diff 僅涉及任務相關檔（config retention 模組、cli session retention sweep、setup 接線、README 行為變更說明、既有測試因預設 30 天而更新時間戳），無與任務無關改動、無備份/暫存檔、無 crates/ 外的 .rs、無憑證、未觸及 scripts／hooks／.claude／.github／AGENTS.md。

逐項核對結果：
- 鍵與型別（FR-176-01、AC-176-03/04）：`parse_value` 僅接受 u64 且 ≥1，錯誤訊息含鍵名 `cleanupPeriodDays` 與實際值；任一層不合法即 `resolve` 回傳 Err，`setup::load_settings` 印錯誤並 exit 1（fail-closed，符合 OQ-1）。
- 預設 30 天（FR-176-02、AC-176-10）：`DEFAULT_CLEANUP_PERIOD_DAYS = 30`，未設鍵回傳 `Days(30)`；35 天前刪除、29 天前保留之邊界測試已通過。
- sweep 時機與非阻塞（FR-176-03）：`spawn_startup_sweep` 背景執行緒、啟動不等待；目錄不存在直接空候選；safe mode 或 settings 不可靠時不 sweep（與平台單範圍描述一致）。
- 判定依據（FR-176-04、AC-176-01/02/06）：`last_used_unix` 優先、`created_unix` 備援，解析失敗或兩欄皆缺皆不刪；最終刪除決定以 record 欄位為準，不做 mtime 粗篩（平台單已說明：AC-176-01 手放 record mtime 新，粗篩會誤保留）。
- 刪除對象與順序（FR-176-05、AC-176-05）：先 messages 後 record；孤兒 `.messages.jsonl` 依 mtime 刪除；record 無 messages 僅刪 record。
- 靜默與失敗語意（FR-176-06、AC-176-09）：單檔失敗只計錯誤不中止，NotFound 容忍；僅 debug 時 stderr 一行統計，不寫 stdout。（平台單差異：ommd 無 `--debug` 旗標，改用既有 `OMMD_DEBUG` 慣例，語義等同，非缺陷。）
- 並發與冪等（FR-176-07/08、AC-176-08）：unlink 語意、NotFound 容忍、無 advisory lock；雙 sweep 競爭測試 errors=0 且最終目錄清空。
- plan 檔（FR-176-12、AC-176-13）：`<uuid>-<seq>.md` 依 mtime 刪除，自訂 plansDirectory 與 `~/` 展開皆支援，唯讀目錄不影響啟動。
- settings 載入一致性（FR-176-10）：managed 層優先，第一個設定此鍵的層勝出；任一層不合法即 fail-closed。（平台單差異：settings.rs/main.rs 已達模組行數上限，改以獨立 retention 模組讀 `SettingsSource` 各層，fail-closed 語義相同，非缺陷。）
- README 已註明預設 30 天行為變更（OQ-2），並說明 3650 長期保留與失敗訊息格式。

已知 flaky 與本 PR 無關：sa201_paste_collapse 在全套負載下偶發 PTY 逾時，單獨跑與重跑皆通過，平台單已註明，不納入本判定。

結論：符合 REQ-176 與 AC-176-01 ～ AC-176-13，建議 PASS；platform 以 merge commit 合入 main。
