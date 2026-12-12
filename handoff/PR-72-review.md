**Task ID:** PR-72-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #72（分支 `pr/event-watch-coproc-write`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7f05c802876751af6f10a7c46373723608f45339
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-72/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-72/PR.diff | 15／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-72/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-72/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-72/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7f05c802876751af6f10a7c46373723608f45339`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-72-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7f05c802876751af6f10a7c46373723608f45339
**Review：** PASS

摘要：2 檔 diff（scripts/event-watch.sh、scripts/tests/coordinator-watch-test.sh，15+/1-）已全部讀完，與 checks.md 自動檢查、files.txt commit 清單及 repo 現有程式碼交叉核對。兩 commit 宣稱：(1) 訂閱請求改在本 shell 寫入 coproc fd（修 #69 回歸：子 shell 拿不到 coproc fd，每 6 秒重連、herdr 事件全失效）；(2) 用大括號群組取代子 shell 重寫，修 shellcheck SC2261。皆達成。核對：`trap '' PIPE` 讓 echo 寫入已關閉管道只回錯誤、不中止腳本；`{ echo "$req" >&"$soc_out"; }` 在本 shell 執行、拿得到 coproc fd；寫入失敗則恢復 PIPE trap、log 失敗、kill socat、wait、return 0，與既有「失敗即重連」行為一致；寫入成功後恢復 trap 進入 while 讀取。未刪除既有行為、無無關改動、無繞過防護（hooks／git-guard／merge-guard／權限設定皆未碰）、無憑證外洩、無備份暫存檔。新增測試四案（請求確實送到 socat、不報寫入失敗、idle 事件觸發推進器、不再有子 shell 寫 coproc fd）邏輯與實作一致，在合入後狀態下成立。流程未改動，無需同步更新 reference 檔；最小回歸修正，未新增 bash 函式或管線，不觸� bash_lint「新增 bash 邏輯」條款。可合入 main。
