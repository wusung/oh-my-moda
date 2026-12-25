**Task ID:** PR-818-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #818（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 397619c354ad9603833d7845f84e438e0a7f3b1e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/PR.diff | 256／390 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `397619c354ad9603833d7845f84e438e0a7f3b1e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 397619c354ad9603833d7845f84e438e0a7f3b1e
**Review：** FAIL

- scripts/py/regress_line.py｜實作缺陷｜main 版號的回歸報告版本鍵全部相同（0.12.0，rc＝inf；L71-L73），`same_line_rows` 的 `not v < cur`（L247）把先前所有 main 報告濾掉，`regressed`（L276-L281）永遠回 None。重現：基準報告 X 為 FAIL（例：regress-acceptance.sh:58 固定取最新正式版 tag 的報告），同線 main 報告 A 的 X 為 PASS（同一版腳本），本次 main 部署 B 的 X 為 FAIL，X 的適用驗收判定為 PASS。預期列入「新出現」並寫 REGRESS triage 單；實際走 regress-acceptance.sh:116 視為既有失敗，修好後再壞不會告警。rc 版號原本可依 rc.N 排序，此防護因部署改跟隨 main 而失效。修法方向：main 版號的先後改用 commit 祖先關係或報告順序判定，並補此情境的測試。

摘要：停用版本控管的主體路徑（release.sh 閘門、推進器規則 1、`deploy-ommd.sh --main`、ci.yml release-bin、合入後不再出版）核對後與 commit 宣稱相符。前次的 `--line` 正規化已補上；上列問題是同一 main 版號在版本先後比較上的另一處。本次只做靜態閱讀，未執行任何測試。

**備註：**
- scripts/regress-acceptance.sh:69 的基準執行檔只接受 rc／正式版版號，`.prev` 是 main 版號時不採用；新納管且本來就失敗的腳本會被算成新失敗。
- reference/scripts.md 沒有新增 scripts/py/deploy_main.py 的條目（reference/ 內 Grep `deploy_main` 無結果）。
- scripts/deploy-ommd.sh 的 `--main` 鎖（fd 7）會被背景啟動的 swe-ommd-reload.sh 繼承，reload 結束前下一輪部署回 SKIP。
- 移除推進器規則 1b 後，`.pump/promote-wait-ids` 不再有人清除；殘留內容仍會影響規則 6 的 qa 派工排序。
- scripts/dashboard-data.sh、scripts/release-status.sh 仍呼叫 `release.sh --lines`，現在只會得到 SKIP 行，版號線資訊為空。
