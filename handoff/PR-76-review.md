**Task ID:** PR-76-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #76（分支 `pr/pr-land-gh-hint`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ef5e22010bbe4467e6852361e02cfb76151cdf74
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-76/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-76/PR.diff | 13／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-76/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-76/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-76/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ef5e22010bbe4467e6852361e02cfb76151cdf74`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-76-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ef5e22010bbe4467e6852361e02cfb76151cdf74
**Review：** PASS

判定：PASS。兩處改動皆符合 commit 訊息宣稱的目的（gh stderr 提示不混入 JSON；mergeable UNKNOWN 稍等重查）。1) scripts/pr-land.sh：gh pr view 的 stderr 改導向臨時檔並由 `trap 'rm -f "$ve"' EXIT` 清理，不再與 stdout JSON 混入（gh ≥2.105 的「gh event listen」提示不再導致解析失敗）；「PR 不存在」的偵測改讀該暫存檔，無行為退化。2) mergeable＝UNKNOWN 時最多重查 PRLAND_UNKNOWN_TRIES（預設 4）次、間隔 PRLAND_UNKNOWN_SLEEP（預設 5s），重查失敗視為 UNKNOWN，耗盡後仍 UNKNOWN 則進入既有 wait_（WAIT）；與 CONFLICTING→FAIL、MERGEABLE→通過的原有分支不變，失敗傾向於等待而非誤合併。scripts/tests/pr-flow-test.sh 的 mock 同步補上 stderr 提示、UNKNOWN 計數檔（$L/unk-<n>）與 PRLAND_UNKNOWN_SLEEP=0，並新增「提示存在時仍正確解析且仍 WAIT」、「2 次 UNKNOWN 後重查為 MERGEABLE → READY」、「持續 UNKNOWN → WAIT」、「CONFLICTING → FAIL」等測試。未繞過任何防護（pr/ PR 動程式碼仍 FAIL、核准邏輯不變），無憑證外洩、無備份/暫存檔殘留、無無關改動；對外判定合約未變（UNKNOWN 仍最終 WAIT），reference 檔無需同步。建議平台以 merge commit 併入 main。
