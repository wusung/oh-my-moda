**Task ID:** PR-680-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #680（分支 `pr/pump-rel-triage-route`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 8738cc825626a963bdb7172b3a980b8241bea37b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-680/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-680/PR.diff | 8／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-680/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-680/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-680/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8738cc825626a963bdb7172b3a980b8241bea37b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-680-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8738cc825626a963bdb7172b3a980b8241bea37b
**Review：** PASS

摘要（只讀碼，未執行測試）：規則 3c 分派把 `*-rel-triage.md` 送 rel-triage，`*-triage.md`、`RELEASE-fail-*`、`REGRESS-*` 的收件人不變，與 commit 宣稱一致。新訊息中的單據路徑後接空白，`rel_start.py` `record` 能正確取出並記入工作紀錄。triage 巡檢提示的 `grep -v -- -rel-triage.md` 語法正確。新增測試抽出分派行實跑四種檔名，抽取字串在 pump.sh 只有一處符合；automation.md 規則 3c 已同步。未見無關改動、繞過防護或憑證外洩。

非阻斷觀察：新訊息只要求在 Reply 寫進度與派出的交接單絕對路徑，沒有提到不需派單時要寫 `**不需修：**`。`is_reply_done` 與 `rel_start.py` `job_done` 只認這兩種內容，所以 rel-triage 若做完但沒派單、也沒寫任何 handoff 絕對路徑，該單在 72 小時視窗內仍會每 30 分鐘重推，tab 也不會自動關閉。此判定條件是既有行為，可於後續在訊息補一句。
