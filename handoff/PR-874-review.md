**Task ID:** PR-874-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #874（分支 `pr/regress-reap`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** c5e9724837185e5d96fab9a4ee23dd022b4fe1d6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-874/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-874/PR.diff | 96／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-874/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-874/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-874/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c5e9724837185e5d96fab9a4ee23dd022b4fe1d6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-874-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c5e9724837185e5d96fab9a4ee23dd022b4fe1d6
**Review：** PASS

審查範圍：.claude/skills/oh-my-moda-workflow/reference/scripts.md、scripts/py/regress_pin.py、scripts/regress-acceptance.sh、scripts/tests/test_regress_pin.py（4 檔，+96/−4，與 files.txt 一致）。唯一 commit c5e972483「回歸測試結束時收掉本輪殘留的 ommd 與 tmux」；head 與 files.txt 一致。自動檢查項目（checks.md）無例外：無 crates/ 改動、無重複巢狀目錄、無備份／暫存檔、無衝突標記、無可疑憑證，未觸碰 scripts/py/pr_policy.py 或其他資源／策略路徑。

改動核對：
1. regress_pin.py：clean 新增 `--sandbox`；在刪除 regress-pin-* 且含 .pin.json 的目錄前，先以 SIGTERM（2 秒寬限）→SIGKILL 收掉 argv[0] 在本 pin 目錄下的行程，以及 -S socket 在本沙盒內的 tmux 伺服器與子孫；本身與祖先行程自除，不會殺回呼叫的 regress-acceptance.sh；只讀 /proc cmdline，不讀 cwd/exe。sandbox 路徑門檻 count("/") >= 3，boot-sandbox.sh 輸出 /home/ubuntu/Workspace/ommd-sandbox/YYYYMMDD-HHMMSS（5 斜線），符合；SB 未給時降級為只刪目錄，不會誤刪。
2. regress-acceptance.sh：EXIT trap 已改為 clean "$PD" --sandbox "${SB:-}"；SB 已由 boot-sandbox.sh 取得，達到 commit 所說「結束時收掉本輪殘留的 ommd 與 tmux，再刪目錄」。
3. scripts.md：reference 與 clean 新簽名同步更新，無流程改動未同步到 reference 檔。
4. test_regress_pin.py：新增 test_clean_reaps_only_this_runs_processes，驗證只收本輪 pin 目錄行程與本沙盒 tmux，別輪 regress-pin-* 與他沙盒 tmux 保留，目錄隨之刪除。

呼叫路徑核對：regress-acceptance.sh 以 pin 第二欄 PBIN（regress-pin-*/ommd 完整路徑）作為 $PBIN 傳給驗收腳本，驗收腳本以 "$BIN" 執行 ommd，故殘留 ommd 的 argv[0] 會以本 pin 目錄開頭，reap 能命中；設計自洽。

判定：無可重現缺陷、無未達成驗收條件、無安全或資料遺失問題、無會讓流程腳本讀錯的文件內容 → PASS。

**備註：**
- 新測試以 `tmux -c <指令> -S <socket>` 模擬沙盒 tmux 伺服器；repo 既有 tmux 用例皆為 `tmux new -d …`（scripts/tests/hooks-test.sh:601），未見 `-c` 用例，且 scripts/tests/test_ci_test_skips.py 顯示環境可能沒有 tmux（缺 tmux 時 Popen 會拋 FileNotFoundError，測試會錯誤結束）。未於本輪執行測試（無執行 shell 權限），建議 platform 在 CI 上確認該測試穩定，必要時補 skip guard（shutil.which("tmux")）。屬推測性風險，不列為 FAIL。
- clean 的 sandbox 門檻 count("/") >= 3：若未來 boot-sandbox.sh 輸出淺於三層的路徑，tmux 收割會靜默不發生；目前路徑為絕對五斜線路徑，不影響。
