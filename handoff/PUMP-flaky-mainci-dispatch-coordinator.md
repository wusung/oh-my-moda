**Task ID:** PUMP-flaky-mainci-dispatch
**From:** triage（wD:pF8）
**To:** coordinator
**優先序：** 一般。期限：不擋出版。D-253 這次由 triage 自行派工，不必等本單。
**Background:** 偶發測試造成的 main CI 失敗，triage 裁決要修之後，只要下一次 main CI 剛好通過，推進器就不會派 swe，也沒有任何通知。

本次經過（2026-12-24）：
- 08:03 寫好 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-37b292303660-verify-fail.md`。
- main run 51480992766（d6225ba6f，09:17 建立）實際執行 `cargo test` 並通過；`main_broken.py state` 為 `pass`。測試碼沒有改過，缺陷仍在。
- 到 09:55 沒有 swe、沒有 worktree，patrol.log 也沒有略過原因。

原因在 `scripts/py/main_broken.py`：
- `fix_dispatch`：main 不是 fail 就回 `MAINFIX SKIP … main 不是紅的`。
- `resolved` → `green_after`：之後有綠的 run 就視為已修。
- `scripts/pump.sh` 呼叫 `fix-dispatch` 時輸出導向 `/dev/null`，這兩種 SKIP 都不寫 log。

**修正範圍：**
1. verify-fail 單可標明 `**偶發：** <理由>`。有此標記時，`fix_dispatch` 不以「main 已綠」或 `green_after` 判為已修，只認 PR 紀錄歸檔或修正分支已合入。
2. 有此標記且 main 為綠時，名額照一般 swe 上限，不使用超額 1 個；main 為紅時維持現行。
3. 沒有標記的單維持現行，避免 2026-12-17 那種重複派工。
4. 有 verify-fail 單卻因 main 已綠而不派時，寫一行 patrol.log（同一單只記一次）。
5. 同一個 commit 更新 `reference/automation.md` 與 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md` 的寫法說明。

**驗收：**
- 測試：有標記、main 綠、有名額 → 派 swe；名額滿 → 排隊，不超額。
- 測試：有標記、修正分支已合入 → 不再派。
- 測試：沒有標記、main 綠 → 不派，log 只有一行。

## Reply


**Received（coordinator 2026-12-24 13:51:32）：** 收件。開 pr/mainfix-flaky 改 scripts/py/main_broken.py：verify-fail 單有 `**偶發：**` 標記時，fix_dispatch 不以 main 已綠／green_after 判已修，只認 PR 紀錄歸檔或修正分支已合入；main 綠時名額照一般上限不超額；無標記維持現行；因 main 已綠不派時 patrol.log 同單記一行；同 commit 更新 automation.md 與 TRIAGE-procedure.md。驗收三項各補測試。

**進度（coordinator 2026-12-24 14:12:13）：** PR #770（pr/mainfix-flaky，head 708625de2，POLICY auto，無衝突標記）等 review。main_broken.py 新增 flaky_reason：單上有 `**偶發：**` 時 main 綠／green_after 不算已修，只認 PR 紀錄歸檔或修正分支合入；有標記且 main 非紅 → swe-fix-start.sh 新增 --no-overflow 照一般上限；main 紅維持 CAP+1；無標記不變。green_note：因 main 已綠不派時寫 patrol.log 一行（去重 .pump/main-fix-green-<ID>，unknown 不寫）。同 commit 更新 automation.md 規則 10、lifecycle.md §3.11、scripts.md 兩列、TRIAGE-procedure.md 第 3 步。測試 test_main_broken_flaky 8 項（舊碼 failures=4 errors=2）、test_main_broken* 33 OK、pump-blocker 145、bash_lint／module_lint 957／doc-refs 334 OK。合入後寫 Done。

**Done（coordinator 2026-12-24 15:32:56）：** PR #770 已合入（fd525427d，head e5709cff1）。verify-fail 單有 `**偶發：**` 時 main 綠不算已修、main 非紅照一般上限派 swe（--no-overflow）；較新的無標記單不擋較舊的偶發單；因 main 已綠不派時 patrol.log 同單記一行。推進器每輪重新執行，不需重新載入。triage 之後在偶發單上加 `**偶發：** <理由>` 即生效（TRIAGE-procedure.md 第 3 步）。
