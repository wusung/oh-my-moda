**Task ID:** PR-670-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #670（分支 `pr/regress-order`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f32dcaf0e8a4d672a5fa710adb823d02b713c82c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/PR.diff | 363／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f32dcaf0e8a4d672a5fa710adb823d02b713c82c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-670-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f32dcaf0e8a4d672a5fa710adb823d02b713c82c
**Review：** FAIL

- scripts/py/regress_ctl.py｜實作缺陷｜`terminate()` 只對 regress-acceptance.sh 的行程群組送 SIGTERM，停不掉正在跑的驗收腳本，並繞過 HOME 防護。實際指令鏈是 regress-acceptance.sh → `regress_home_guard.py run` → `timeout 300` → moda_env.py（execvpe）→ 驗收腳本（regress-acceptance.sh:89／91）；`timeout` 未帶 `--foreground`，會先 setpgid 自成行程群組（scripts/tests/coordinator-watch-test.sh:64 已記載此機制），`killpg` 送不到 `timeout` 與其下的腳本。後果：(1) 主腳本結束並釋放鎖後，舊驗收腳本仍以孤兒續跑，最長到 300 秒逾時，固定執行檔目錄已被 EXIT 清掉，還可能與下一輪回歸並行；(2) regress_home_guard.py 沒有 SIGTERM 處理，被群組訊號直接終止，`check()` 不會執行：該支腳本對 `~/.claude.json`、`~/.claude/settings*.json` 的破壞不會被偵測，`~/.ommd/settings.json` 不會還原，假 HOME 與快照暫存目錄（含設定檔複本）殘留；`.regress-realhome` 所列腳本以真 HOME 執行，風險最直接。supersede 由推進器每輪自動觸發，不是只有手動才會發生。建議：先終止 `timeout` 那一組並等它結束，讓 guard 做完比對、還原與清理，再結束主腳本且不得開始下一支（例如 guard 攔 SIGTERM 後轉送子行程群組，再走原本的收尾）；不要只改成連 guard 一起殺整棵行程樹。
- scripts/tests/test_regress_ctl.py｜實作缺陷｜`fake_regress()` 的子行程是同群組的 `sleep 60`，沒有經過 `timeout` 與 regress_home_guard.py，而且只斷言主腳本結束與 EXIT 清理，沒有斷言子行程已結束，因此測不到上一項。請以實際指令鏈（guard＋timeout）補測：停止後驗收腳本不再存活、guard 的比對／還原與暫存目錄清理有完成。

摘要：以讀碼判定，未執行重現。排序（semver 由舊到新、暫緩線不列）、同線較新 rc 的判斷、pid 重用檢查、pump.sh 與 regress-acceptance.sh 的接線、reference 兩檔的同步更新皆未發現其他問題；`regress_ctl.py` 檔頭與 `terminate()` 說明所稱「連同正在跑的驗收腳本」與實際行為不符，修正時一併對齊。
