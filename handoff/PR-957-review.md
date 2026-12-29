**Task ID:** PR-957-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-381 的 PR #957（swe 分支 `SA-381-swe-20262588`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 153400c71aa89ce9b9e203528dddf254331f9c0b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-381 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-381-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/PR.part-01.diff | 1918／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-957/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `153400c71aa89ce9b9e203528dddf254331f9c0b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-957-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 153400c71aa89ce9b9e203528dddf254331f9c0b
**Review：** PASS

SA-381（PR #957，REQ-332 第 1 批：FR-332-01～04、06～13；AC-332-01～07、10、12；NFR-332-01、02）共 27 檔，diff 全部讀完（docs/notes/swe/SA-381.md、docs/usage.md、oh-my-moda/crates/oh-my-moda-agent/... 與 oh-my-moda/crates/oh-my-moda-cli/... 下的 Rust 與測試檔）。與驗收條件逐項比對：

- 載入（FR-332-01／02）：scan 只收 `.md`（副檔名區分大小寫）、上層／`/` 連結不進入、真實路徑去重、深度上限 8、每根 10,000 項目上限、1 MB 單檔上限、O_NONBLOCK 開啟；priority managed > --agents > 專案（近者優先、repo 根為邊界）> 使用者，同目錄同名取路徑排序最後者並單一警告。A1～A8 均有對應單元測試。
- 略過（FR-332-03／A7）：無 name／無 frontmatter 靜默略過；缺 description、name 非法（`-` 開頭、含 `:`、超過 256、控制字元）、YAML 錯誤、空 tools 單檔略過，不影響其他代理；`ommd doctor` `Agent files` 區段列出路徑與原因，路徑經 `clean`（控制碼不外洩）。
- 停用（FR-332-04／A9、A10）：`--bare`、`--safe-mode`（既有提前返回攔截，不執行 register_into）、`--setting-sources user|project` 控制層。
- 欄位（FR-332-06／07）：name／description 必填、tools/disallowedTools 支援逗號字串與 YAML 清單、model／effort／maxTurns 解析保存；skills、hooks、mcpServers 等第 3、4 批欄位忽略並單檔單警告，hooks／mcpServers 寫明「不會執行」，permissionMode 寫明「尚未支援，沿用主會話」。
- 委派（FR-332-09／10／11，AC-332-07 B3～B5）：schema `subagent_type` enum 與說明文字同一來源（`- <名稱>: <說明> (Tools: …)`），被 deny 的不列、全部 deny 時不輸出空 enum；未知名稱回工具錯誤並列可用名稱、不送子代理請求；`Agent(<名稱>)` deny 回 `Agent type '<名稱>' has been denied by permission rule 'Agent(<名稱>)'.`；tools／disallowedTools 套用後無可用工具（內建未被整個拒絕，或目前 MCP 工具）時回 `would be spawned with zero tools — refusing.`，不建立子代理記錄、不送請求。
- AC-332-10（hooks 不執行）：代理檔 hooks 不觸發，stderr 警告；settings.json 的 hooks 對照執行。
- AC-332-12（NFR-332-02）：指向上層的符號連結不進入，正常啟動；掃描迴圈由 visited 真實路徑阻斷。NFR-332-01 的 1 MB 上限已實作並測試；50 ms 載入上限未量測（見備註）。
- CI：d084 舊行為測試已改寫為拒絕行為（run 52437814892 d084_ 11 passed），sa381_ 14 passed（run 52438016306）、d313_ 7 passed（run 52438304832），同 head 已顯示 PASS，不以「測試會失敗」列為 FAIL。
- 衝突檢查：無衝突標記、無備份／暫存檔、無巢狀重複目錄、未改 scripts／hooks／.claude／.github／AGENTS.md、無憑證，所有 .rs 均在 crates/ 下。

**備註：**
- B5 錯誤訊息不附規則來源（與 REQ 原文的 ` from userSettings.` 略出入），已在 SA-381.md 與 docs/usage.md 註記，待 PM 裁決，不列為 FAIL。
- effort、maxTurns、permissionMode 僅解析保存並警告，不套用到模型請求或權限模式（第 1b 段；AC-332-08 不在 SA-381 驗收集合；AC-332-06 以欄位保存與警告驗證）。
- NFR-332-01 的 50 ms 載入上限未量測（本機不跑 cargo，無實測數字）；1 MB 單檔上限已實作並測試。
- `ommd agent-prompt`、`ommd subagent create` 不載入代理檔（僅 `-p` 與互動模式），已註記為已知限制，不列為 FAIL。
- `--setting-sources` 的 `local` 旗標對代理定義檔無對應層，為預期設計。
