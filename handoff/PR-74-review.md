**Task ID:** PR-74-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #74（分支 `pr/pr-land-gh-hint`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 47ed5ebd9c5819605b2051abdaa200fe2935f699
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-74/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-74/PR.diff | 16／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-74/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-74/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-74/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `47ed5ebd9c5819605b2051abdaa200fe2935f699`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-74-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 47ed5ebd9c5819605b2051abdaa200fe2935f699
**Review：** PASS

審查摘要：pr/pr-land-gh-hint（head 47ed5ebd9c5819605b2051abdaa200fe2935f699，commits cbfdd0c6、47ed5ebd）共改 2 檔，16 行新增／3 行刪除，皆為 scripts/pr-land.sh 與 scripts/tests/pr-flow-test.sh，與 commit 訊息宣稱目的一致（mergeable UNKNOWN 時稍等重查；gh pr view 的 stderr 不混入 JSON）。未動到程式碼檔，未刪除既有行為，無無關改動；未繞過 hooks／git-guard／merge-guard／權限設定；無憑證或憑證路徑外洩；無需同步更新 reference 檔。

逐項檢查：cbfdd0c6 採 mktemp 臨時檔＋`trap 'rm -f "$ve"' EXIT` 將 stderr 寫入 "$ve"，gh ≥2.105 的「gh event listen」提示不再混入 stdout JSON，jq 解析不會失敗；gh 失敗時仍從 "$ve" 比對「no pull requests found／could not resolve」並 fail "PR 不存在"，無誤判風險。47ed5ebd 在 UNKNOWN 時最多重查 ${PRLAND_UNKNOWN_TRIES:-4} 次、每次間 ${PRLAND_UNKNOWN_SLEEP:-5}s；重查後仍 UNKNOWN 則 PR WAIT，維持既有「UNKNOWN→WAIT」行為，不誤判為 FAIL；MERGEABLE 與 CONFLICTING 分支不受影響。G() 已帶 timeout 60，在 set -uo pipefail 下的管線失敗會被 `|| mergeable=UNKNOWN` 捕捉，不會中斷腳本。測試腳本新增 $L/gh-hint 的 stderr 提示模擬與 $L/unk-<n> 前 N 次回 UNKNOWN 模擬，並 export PRLAND_UNKNOWN_SLEEP=0 避免實際等待；新增案例驗證 stderr 提示照常解析仍 WAIT 未核准、UNKNOWN 重查後 READY、UNKNOWN→WAIT、CONFLICTING→FAIL，預期行為皆成立。

未發現需修正或需求待釐清項目，判定 PASS；非資源類／策略面路徑，可由 platform 以 merge commit 自動合併。
