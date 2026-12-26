**Task ID:** PR-471-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #471（分支 `pr/gitleaks-tool-error2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4a098eb24163db7e2717b01235fbb781608b278b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-471/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-471/PR.diff | 197／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-471/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-471/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-471/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4a098eb24163db7e2717b01235fbb781608b278b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-471-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4a098eb24163db7e2717b01235fbb781608b278b
**Review：** PASS

改動達成 commit 宣稱目的：gitleaks 判定移到 scripts/py/gitleaks_scan.py，報告為非空 JSON 陣列才算發現（exit 4 → push-remote fail alert），exit 非 0 但報告空／不存在／非 JSON 或無法執行算工具錯誤（exit 2 → push-remote 仍拒推、exit 1、訊息不稱憑證），維持 fail closed。push-remote.sh 中 `hits=$(python3 … 2>&1 | tail -1); rc=$?` 在 set -o pipefail 下取得 python 的 exit；hits 非 local 宣告式賦值，$? 不被遮蔽；python 本身崩潰或不存在時 rc 非 0/4，落到執行錯誤分支，仍拒推。先刪舊報告避免沿用上一輪結果，有對應測試。gitleaks 仍以 --redact 執行，cwd 與 source「.」與舊寫法相同，--log-opts 參數展開不變。exit code 語意改變（工具錯誤由 4 改為 1）已同步 lib-roles.sh push_main 註解、push-remote.sh 檔頭與 reference/scripts.md；release.sh 對 exit 1 走推送失敗路徑，行為合理。新 unittest 位於 scripts/tests/test_*.py，會被 ci.yml 的 unittest discover 執行；push-remote-branch-test.sh 複製 gitleaks_scan.py 並新增第 11 段覆蓋磁碟滿情境、quiet 不通知、通知文字不含「疑似憑證」、stderr 存檔、錯誤排除後仍正確判定發現。未見繞過防護、憑證外洩、備份暫存檔或無關改動。leaks() 為避免 bash_lint 把改動的定義行視為新函式而另起一行 `local rc`，函式邏輯實質移往 Python，符合 lint 意圖，不視為繞過。非阻擋觀察：gitleaks_scan.py 的 CTRL 正規式第一個分支 `[\x00-\x1f\x7f]` 會先吃掉 ESC，ANSI 色碼的 `[31m` 殘留在訊息中（僅影響顯示）；subprocess timeout 600 秒為新增上限，逾時歸為工具錯誤、仍拒推。
