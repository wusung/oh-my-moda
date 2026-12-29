**Task ID:** PR-957-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-381 的 PR #957（swe 分支 `SA-381-swe-20262588`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a0027d86d8bb2b738afa6e10c32d7b811357c270
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-381 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-381-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/PR.part-01.diff | 1889／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a0027d86d8bb2b738afa6e10c32d7b811357c270`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-957-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a0027d86d8bb2b738afa6e10c32d7b811357c270
**Review：** PASS

SA-381（PR #957，head a0027d86d8bb2b738afa6e10c32d7b811357c270）：已讀完 checks.md、files.txt 與兩份 diff，並核對 REQ-332（FR-332-01～04、06～11；AC-332-01～07、10、12；NFR-332-01、02）與合併單 1a 範圍。實作涵蓋 `subagent/files/` 掃描/解析/載入（O_NONBLOCK、1 MB 上限、深度 8、10,000 項目截斷、連結不進入根上層、真實路徑去重）、frontmatter 與 `--agents` 共用 `definition_to_agent`、優先序 managed＞`--agents`＞專案＞使用者＞內建、B3 零工具拒絕、B5 deny 清單與呼叫錯誤、B1 清單文字、`--bare`/`--safe-mode` 不載入、`--setting-sources` 控制各層、`ommd doctor` `Agent files` 區段，文字皆經 `clean`。CI 已綠：sa381_ 14 passed、sa035_ 55 passed、doctor 10 passed、subagent --lib 66 passed、module_lint OK 1219。未發現可重現缺陷，無與任務無關的改動、無 scripts／hooks／憑證、無巢狀重複目錄、無衝突標記。

**備註：**
- AC-332-06 的 effort 部分未達：欄位已解析保存並警告，模型請求端未套用，1b 補（lead 裁決，合併單已註記）。
- maxTurns 僅保存未套用；子代理工具集合與主會話同步（FR-332-08「不得超出主會話」）待 1b，與 D-313 衝突。
- B5 訊息省略 ` from userSettings.`：`permissions.deny` 不保留規則來源，待 PM 裁決；測試以現行訊息斷言，與實作一致。
- REQ-165 agents 鎖定未支援；`ommd agent-prompt`、`ommd subagent create` 不載入代理檔；NFR-332-01 50 ms 尚未量測；AC-332-12 僅單元測試，無整合測試；managed 層（/etc）無整合測試（寫入權限限制）。以上皆為合併單「未涵蓋（1b 或之後）」已註記，非本 PR 缺陷。
- 管理目錄固定 `/etc/oh-my-moda/.claude/agents`，不提供環境變數覆寫（OQ-3）。
