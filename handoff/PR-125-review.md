**Task ID:** PR-125-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #125（分支 `pr/swe-local-check-test`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 81db5f7d16c393585245abdbaeca5c296bf49651
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-125/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-125/PR.diff | 49／29 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-125/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-125/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-125/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `81db5f7d16c393585245abdbaeca5c296bf49651`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-125-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 81db5f7d16c393585245abdbaeca5c296bf49651
**Review：** PASS

判定摘要：PR #125 頭銜「swe 開 PR 前本機跑 cargo check 與 cargo test（cargo 閘門放行 -wt/ 的 check／test）」已完全達成，全部改動均圍繞同一 commit 目的，沒有無關改動。cargo_gate.py 新增 LOCAL_OK 放行規則：<主 tree>-wt/ 目錄下的 cargo check／test（含 c／t 別名與 +stable 等前綴）放行，主 tree、ommd-sandbox、build／install／clippy/run 以及 --manifest-path 指回主 tree 仍被擋（exit 3），CI 維持最終判定，未繞過任何防護；條件與 cargo-limit.sh 傳入含子命令 argv 的呼叫方式相容。scripts/tests/test_cargo_gate.py 補齊對應斷言（build 仍全面擋下、-wt/ 僅放行 check／test、manifest 逃逸仍擋、非專案目錄仍放行），與新閘門邏輯自洽。所有文件與腳本（SKILL.md、handoff.md、lifecycle.md、roles.md、scripts.md、lib-roles.sh、pump.sh、pr_merge.py、pr_pump.py、swe_facts.py、swe-fix-start.sh、swe-redo-start.sh）已同步更新為「本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過後才 commit；CI 仍為最終判定」，日期標註 2026-12-14，彼此無矛盾。未發現引號／跳脫錯誤、錯誤被吞掉、刪除既有行為、備份／暫存檔、衝突標記，亦無憑證或憑證路徑外洩。

非阻塞觀察：scripts/lib-roles.sh 已滿／無待辦分支的巡檢 echo 訊息仍寫「本機不編譯」，與同檔另一分支及新規則不一致，建議同步改為「本機先跑 cargo check／test 通過後才 commit」，僅屬文件同步問題，不阻塞合併。
