**Task ID:** PR-844-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-220 的 PR #844（swe 分支 `D-220-swe-20262457`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b3cd5e8361bf7f29341145bbaa9c2b52b6b54bf7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-02.diff | 2282／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b3cd5e8361bf7f29341145bbaa9c2b52b6b54bf7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b3cd5e8361bf7f29341145bbaa9c2b52b6b54bf7
**Review：** FAIL

- D-220｜實作缺陷｜`find` 條件在括號內用 `-o` 時，起點被誤判為已排除，刪除家目錄的寫法不判為關鍵路徑。輸入：`find ~ \( -name x -o -type d \) -exec sh -c 'rm -rf "$1"' _ {} \;`，allow `Bash` 或 bypassPermissions。`oh-my-moda/crates/oh-my-moda-config/src/permission/protected/found.rs:90` 只在 `depth == 0` 時把 `-o`／`-or`／`,` 標為 `unsure`，第 92 行仍讓括號內的 `-name x` 設定 `excluded`，第 45 行因此得到 `includes_start = false`。剩下的候選只有「未知」與 `~/…`，兩者搭配 `rm -rf "$1"` 都不算關鍵路徑；但 `~` 本身符合 `-type d`，實際會執行 `rm -rf` 家目錄。違反 `docs/usage.md` 本 PR 新增的敘述「起點是家目錄、`/` 等關鍵路徑時，`rm -rf "$1"` 也算」與 D-194 a06 的防護目的。

修正方向：任何深度的 `-o`／`-or`／`,` 都標為 `unsure`，或只讓確定以「且」連接的條件排除起點。`protected/tests/indirect.rs` 加入上述命令與 `find / \( -name x -o -type d \) …` 兩個回歸案例。

以上依 diff 靜態推導，本 tab 無法執行命令，未實跑。

**備註：**
- `found.rs:92` 的 `-name`／`-iname` 只要含一般字元就排除起點；起點目錄名稱本身符合樣式時（例如 `find ~ -name <家目錄名稱>`）同樣不判為關鍵路徑。現有測試預期 `find ~ -name node_modules …` 不命中，屬設計取捨；可改為與起點的 basename 比對。
- `permission_rules/bash/targets.rs` 的 `may_add_links` 只認 `mv`、`ln`、帶選項的 `cp`；由規則放行的其他程式（例如 `tar`）建立連結後，acceptEdits 仍放行後續檔案命令。REQ-153 未要求涵蓋，屬推測性風險。
- PR 說明載明最後一次合併 main（#845）後未重跑完整測試，由 CI 判定。
