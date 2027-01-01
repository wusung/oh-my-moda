**Task ID:** PR-1172-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-429 的 PR #1172（swe 分支 `D-429-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1f8409d4971527d0864fc7261c402ff9a0aadd16
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-429 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-429-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/PR.diff | 210／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1f8409d4971527d0864fc7261c402ff9a0aadd16`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1172-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1f8409d4971527d0864fc7261c402ff9a0aadd16
**Review：** PASS

任務 D-429（PR #1172）：沙箱內不得改寫使用者的 MCP 設定檔。`policy.rs` 已將 `~/.claude.json` 與舊檔 `~/.claude/mcp.json` 加入 `protected()` 清單，與 `~/.ommd.json` 一起在任何 `allowWrite` 下（含明列該檔）皆唯讀，不能改寫、建立或改名；`docs/usage.md` 同步更新說明並標註 v0.12.0 起生效。新增 `d429_user_mcp_config.rs` 4 項測試（寫入／改名覆蓋／改名離開／mkdir 後寫入，各以現有與不存在兩種狀態，並以 `~/` 與明列該檔兩種 allowWrite 執行；另以 `ommd mcp add --scope user` 對照沙箱外寫入正常）。合併單與 CI 回報 d429_* 4 項 QUICK PASS（run 53085826398；本機 `quick_test.py check oh-my-moda-cli` 亦 QUICK PASS）。驗收條件 1、2 均達成。無衝突標記、無 crates/ 外 .rs、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無本 PR 引入的憑證、無備份暫存檔與巢狀重複目錄。

**備註：**
- docs/usage.md:4867 的「private-key」自動標記為預先存在的環境變數說明（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），不在本次改動區間，非本 PR 引入。
- 作者已記載已知限制：`ommd purge` 以改名方式寫入 `~/.claude.json`，執行中命令的保護會失效，不在本 PR 範圍。
- main.rs 中的 `// d345` 等註解行為 TESTLIST 錨點（commit 07e207d154，避免各任務相鄰插入衝突），非無關改動。
