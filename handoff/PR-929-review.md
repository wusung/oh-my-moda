**Task ID:** PR-929-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #929（分支 `pr/quick-test`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** eca8fbd92b9f571a16a6fb5ada41d06db287cfae
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-929/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-929/PR.diff | 292／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-929/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-929/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-929/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eca8fbd92b9f571a16a6fb5ada41d06db287cfae`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-929-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eca8fbd92b9f571a16a6fb5ada41d06db287cfae
**Review：** PASS

七檔改動（292＋／－2）與 commit 訊息「開 PR 前的快速檢查改用 GitHub Actions（mxl runner）」一致：新增 `.github/workflows/quick-test.yml`（僅 workflow_dispatch、mxl 自架 runner、30 分鐘逾時、`contents: read`、所有 `uses:` 釘 SHA、`checkout ref` 為輸入的 40 位 sha）、`scripts/py/quick_test.py`（推任務分支、觸發 workflow、輪詢至完成、解析結果、最後一行 `QUICK PASS <url>`／`QUICK FAIL <原因>`、exit 0／1）、`scripts/tests/test_quick_test.py`（六個案例：通過欄位檢查、--lib 目標、workflow 失敗、零測試不通過、拒絕 main／pr/x／未 commit／已有 OPEN PR、輸入非法、push 失敗不觸發 workflow）、`.github/actionlint.yaml`（mxl 自訂標籤），並同步更新三份 skill reference（guards.md／roles.md／scripts.md）記錄 mxl runner 例外與新指令。

正確性核對：quick_test.py 對 package/filter 做白名單驗證後再呼叫 git/gh；`push-remote.sh --branch` 對任務分支（`is_task_branch` → `push_kind`＝PR）需 `OMMD_PR_PUSH=1`（quick_test.py 已傳）並通過 `check-ref-format`；workflow 僅收 `workflow_dispatch`（fork 觸發不到）、結果不列入合併／部署判定，與 guards.md／roles.md 的 2026-12-28 例外說明一致；Cargo 使用持久 target，超過 40 GB 自動清空重編；測試檔與實作對應（`concl != success` 即 FAIL；`ok. [1-9]\d* passed` 判零測試失敗）。無可重現缺陷、無衝突標記、無備份／暫存檔、無資源類／策略面路徑；guards.md:10、:14 的 "moda-master-key" 命中為預先存在、未改動之行，非本 PR 引入。

**備註：**
- quick_test.py 以 `gh workflow run quick-test.yml --ref main` 觸發：quick-test.yml 須已存在於 main，故本 PR 合入前執行會找不到 workflow，合入後正常；屬使用時機，非 diff 缺陷。
- quick-test.yml `runs-on` 含 `Linux`/`X64`，而 `.github/actionlint.yaml` 僅列 `mxl`：若 CI 以嚴格模式跑 actionlint，可能對這兩個標籤發警告（推測性，未實測）。
