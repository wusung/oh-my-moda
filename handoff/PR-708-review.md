**Task ID:** PR-708-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #708（分支 `pr/pump-main-push`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** cb27537bf493b05fbbc31ffc1cce240096afd1c0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/PR.diff | 346／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cb27537bf493b05fbbc31ffc1cce240096afd1c0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-708-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cb27537bf493b05fbbc31ffc1cce240096afd1c0
**Review：** FAIL
- scripts/py/main_push.py｜實作缺陷｜失敗後「1800 秒內不重試、通知冷卻 1800 秒」在實際環境幾乎不會生效，與檔頭宣稱的「不每輪重試轟炸」不符。`push()` 以本機 main sha 完全相等判斷 RETRY，通知 key 也帶 `local[:12]`；但規則 11 緊接在 11b 之前自動 commit 交接單，幾乎每輪都換 sha（patrol.log 2026-12-23：01:33、01:42、01:54、02:03、02:14、02:25 各一次）。失敗原因未解除時（例：同日 01:42～01:43 SA-210-tokens.sh 被 push_policy 擋住 3 次；gitleaks 命中同理），每輪都會再跑 push-remote.sh；其 `fail()` 每次直接 prompt triage、沒有冷卻，coordinator 也因 key 換新而繞過冷卻再收一次。建議：通知 key 改用不隨 commit 變動的值（例如失敗原因去掉 sha 與 commit 數後的摘要）；重試節流也不要只靠 sha 相等，例如同類失敗在 RETRY 內即使 sha 已變也不重跑，或先以 push_policy.py 確認阻擋已解除才重推。並補測試：FAIL → 新增一個 commit → 再執行，斷言 push-remote.sh 呼叫次數與通知 key 不增加（現有 test_push_fail_notifies_once 只測 sha 不變）。

摘要：以靜態閱讀核對，未執行測試。其餘部分沒有發現缺陷：只在主 tree 位於 main 且無進行中 merge 時推送；推送走 push-remote.sh 一般模式，保留 pr-land 鎖、push_policy、gitleaks，不 force；遠端領先時不 pull／merge，交由規則 0；PUSH OK／SKIP／FAIL 的判讀與 push-remote.sh 實際輸出相符；pump.sh 的通知行格式與既有規則一致；automation.md、scripts.md 已同步更新；沒有無關改動、憑證或備份檔。修正上列問題時，automation.md 規則 11b 的重試與 key 說明須一併更新。
