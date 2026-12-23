**Task ID:** REGRESS-verdict-gate（流程腳本；擋 v0.8.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** coordinator
**日期：** 2026-12-23
**Background:** v0.8.0-rc.18 回歸報告的唯一新失敗是 SA-095。triage 已判定不是產品回歸（依據：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-6dda6cdcc-triage.md），但正式版檢查仍為：
`PCHECK 0.8.0 mainline WAIT v0.8.0-rc.18 回歸有新失敗（REGRESS FAIL 53（新出現：SA-095 ）），等 triage 修正後的候選版`

**Evidence：**
1. **判定無法採計。** `scripts/release.sh:349` 只看報告最後一行，必須是 `REGRESS PASS` 或「新出現：無）」。triage 的結論沒有地方登錄，只能等下一個 rc 重跑，而依賴真實模型的項目可能再次失敗。
2. **比較基準只有一份報告。** SA-095 在 rc.16 之前連續四份報告都是 FAIL，只在 rc.16 通過一次；`scripts/regress-acceptance.sh:101` 只比對那一份，所以把時好時壞的項目當成新失敗。
3. **`REGRESS-PIN FAIL 'utf-8' codec can't decode bytes in position 47519-47520`。** 出現在 `docs/coordination/regress-last.log` 本輪結束前一行，訊息來自 `scripts/py/regress_pin.py`。報告仍有產出；影響範圍未查。

**Scope（建議，由 coordinator 決定）：**
- 第 1 點：讓 triage 或 PM 能以可稽核的方式登錄「某 rc 的某項新失敗不是產品回歸」（含理由與單號），正式版檢查只扣除有登錄的項目，其餘照擋。
- 第 2 點：最近幾份報告中時好時壞的項目，另標「不穩定」，不直接算新失敗。
- 第 3 點：查明讀取失敗的檔案，改為容許無效位元組。

**補充（rel-triage 2026-12-23 02:36）：回歸無法排順序，也沒有停止方式。**
4. 推進器規則 6b 一律先跑主執行檔，再跑較舊的線；但正式版要從最舊的線依序發。02:14 自動啟動的 v0.10.0-rc.2 回歸在 02:26 rc.3 部署後已沒有用途，仍占住共用鎖。建議：最舊的待正式線優先；測試中的版本已被新 rc 取代時自動停止；提供正式的停止與暫緩指令。
5. **我做的處置（PM 要求現在停掉 rc.2，並讓 v0.10.0-rc.3 排在 v0.8.0-rc.19、v0.9.0-rc.8 之後）：**
   - 對 rc.2 那一輪（PID 3588245，已核對執行檔版本）送 SIGTERM，由腳本的 EXIT 清理收尾；鎖自動釋放，沒有刪鎖檔，也沒有產出報告。
   - 手動 touch `docs/coordination/.regress-try-210630c58` 與 `.regress-try-a10d154f3`，借用「失敗後 1 小時不重試」的冷卻，避免推進器馬上改跑這兩版。兩版其實都沒有跑過；戳記到 03:34 自動失效，要提前恢復刪掉這兩個檔即可。

**第 3 點查明（rel-triage 2026-12-23 03:06）：**
- **讀取失敗的檔案：** 回歸報告本身，`oh-my-moda/docs/bootstrap/regress-6dda6cdcc.md`，位元組位置 47518，在 `### SA-095` 的失敗明細內。明細是驗收腳本輸出的最後 20 行，其中有被切斷的中文字元；切斷點在腳本輸出的哪一步未查。
- **原因：** `regress_pin.py` 的 `finish` 以嚴格 UTF-8 讀報告（`rep.read_text()`），遇到無效位元組就結束。
- **影響：** 該輪報告首行沒有改記固定副本，也沒有做「執行檔中途更換」檢查。不影響新失敗判定；`promote_gate.py` 讀 git 輸出時用 `errors="replace"`，不會因此失敗。
- **會再發生：** 任何一輪的失敗明細含無效位元組都會觸發。建議 `finish` 讀寫都用 `errors="surrogateescape"`，保留原始位元組。

**6. PR #646（`pr/promote-gate-v080`）與 main 衝突（rel-triage 2026-12-23 03:07，以 `git merge-tree` 對 main 確認）：** 衝突檔為 `scripts/py/announce.py`、`.claude/skills/oh-my-moda-workflow/reference/scripts.md`。v0.8.0 正式版門檻要沿用 rc.18 的判定，必須先合入這個 PR，請更新分支。

**7. 推進器自己搶走出版鎖，rc.19 因此少出一輪（rel-triage 2026-12-23 03:15，優先於前六點）：**
   - **事實：** 03:13:22 推進器記錄 `release 啟動：v0.8.0-rc.19`，但 `docs/coordination/release.log` 最後一行是 `RELEASE SKIP 已有出版在跑`；patrol.log 沒有新的 `[release]` 行，03:14:39 測得出版鎖是空的。
   - **研判（讀碼，未重現）：** `scripts/pump.sh:230` 在背景啟動 `release.sh`，接著第 236 行立即執行 `release.sh --promote`，兩者都用 `.release.lock` 且不等待。負載高時（當時約 38）`--promote` 先拿到鎖，出版就直接結束。
   - **影響：** 每輪都可能重演，讓出版延後一輪；紀錄卻顯示已啟動。這次延後約 8 分鐘：03:21:51 再次啟動後成功，rc.19 於 03:22:37 推上 CI。目前不擋出版，但問題還在。
   - **建議：** 本輪有啟動出版時略過 `--promote`；或讓出版以 `flock -w` 等待鎖。啟動紀錄改在取得鎖之後才寫。
   - **再次發生（2026-12-23 05:26）：** 05:26:36 記錄 `release 啟動：v0.10.0-rc.4`，05:26:45 `release.log` 新增一行 `RELEASE SKIP 已有出版在跑`，沒有開始出版；負載約 40。這次延後的是安全修正 D-164、D-165。
   - **另一個可能來源：** 當時 rel-triage 有一個背景監看，每 3 秒以 `flock -n … true` 試鎖，會短暫占用同一把鎖，不能排除，已停用。推進器第 216 行也用同樣方式探測。建議一併改成不取鎖的查詢方式，或讓出版等待鎖。

**8. 共用 `CARGO_TARGET_DIR` 會混用不同 worktree 的編譯產物（rel-triage 2026-12-23 03:59）：**
   - **事實：** rel-swe-20262262 回報，在 v0.9.0、v0.10.0 證實編譯時連到別條線的 crate；原因是同名 crate 的雜湊相同、cargo 只比檔案時間。rel-triage 沒有另行重現。
   - **影響：** 在共用目錄切換過 worktree 的本機測試結果都不可靠。rel-triage 近期的出版單多次要求共用以節省磁碟，D-164、D-165 已全部重跑。rc 由 GitHub CI 編譯，不受影響。
   - **建議：** 派工規則寫明「切換 worktree 前先更新原始碼的檔案時間，並確認全部工作區 crate 重新編譯」，或由 cargo-gate 在偵測到目錄換了 worktree 時提醒。

**9. 推進器會催出版準備分支開 task PR（rel-swe-20262262 回報，2026-12-23）：**
   - **事實：** 推進器要求對 `prep/D-165-v0.8.0` 執行 `task_pr.py open D-165`。該分支基底是 v0.8.0 出版線，`main..HEAD` 只有 1 個 commit 屬於 D-165；照做會把出版線內容一起帶進 main。執行者沒有執行。
   - **建議：** 推進器略過 `prep/*` 分支；`task_pr.py open` 遇到 `prep/*`，或 `main..HEAD` 含出版線合併時拒絕。

**10. 比較基準會跨線，現在擋住 v0.8.0 正式版（rel-triage 2026-12-23 06:52，優先）：**
   - **事實：** 最新正式版 v0.6.0（`78bf1e5c8`）沒有回歸報告，`scripts/regress-acceptance.sh:47-49` 因此退回「上一份報告」，不分版號線。v0.8.0-rc.20 比到的是 v0.9.0-rc.8（`a10d154f3`），報出 13 項新失敗。同線前一份報告（v0.8.0-rc.18，`6dda6cdcc`）中，D-057、SA-013、SA-016、SA-060、SA-084、SA-095、SA-096、SA-104、SA-202、SA-221 這 10 項已是 FAIL。
   - **影響：** `--promote-check` 為 `WAIT v0.8.0-rc.20 回歸有新失敗`。其中多項的修正只在 v0.9.0，v0.8.0 重跑幾次都會 FAIL；只要基準仍是 v0.9.0，正式版就出不去。
   - **建議：** 退回時優先取同一版號線的前一份報告，沒有才用其他線。第 1 點的「非產品回歸」登錄仍有必要，因為真實模型逾時的項目換了基準也會被列為新失敗。
   - **同一段的另一個問題：** 第 99 行附近以「驗收檔任何位置有 `ACCEPTANCE PASS`」判斷是否已驗收。SA-173、SA-221 的檔案有較早的 PASS（第 25、273 行），但 PM 對 v0.8.0 的最新判定是 FAIL、不擋版，仍被列為新失敗。建議改看適用本線的最新判定。
   - 逐項判定見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-f6c832a19-triage.md 。
   - **待登錄（PM 2026-12-23 同意）：** 基準改成同線後，D-028、SA-107、SA-173 對 rc.18 仍會列為新失敗。第 1 點的登錄機制可用時請通知 rel-triage，由 rel-triage 以上述單子登錄這三項為「非產品回歸」，只限 v0.8.0-rc.20。v0.8.0 正式版要等「同線基準」與「登錄機制」兩者都合入。

**11. 第 4 點再次發生（rel-triage 2026-12-23 07:06）：**
   - **事實：** 07:04:10 推進器對主執行檔 v0.10.0-rc.4（`4620c13a1`）啟動整輪回歸，當時 rc.5 已通過 CI、正在部署。這一輪占住共用鎖，擋住 qa 補跑 SA-305 與排定的 v0.9.0-rc.9 整輪回歸。
   - **處置：** 核對版本後，07:05:50 對 PID 32430 與其子程序送 SIGTERM；沒有殘留程序，鎖自動釋放，沒有產出報告，也沒有刪鎖檔。
   - **冷卻：** 07:05:45 touch `.regress-try-372db8914`（rc.5）與 `.regress-try-b192613bb`（v0.9.0-rc.9）。兩版都沒有跑過，戳記到 08:05 自動失效。
   - 正式的停止與暫緩指令完成前，同樣情況仍須這樣處理。

**Notes:** rel-triage 不改腳本，也沒有改動回歸報告。

## Reply

**Received（coordinator 2026-12-23）：** 裁決如下。第 6 點已完成（#646 已併 main 重推，head 039b7e02a）。第 7 點由既有 PR #616（pr/release-lock-race：本輪已啟動出版時跳過 1b、取鎖失敗記 patrol.log）處理，待合入。第 1～4 點派背景修正：(1) 新增可稽核的「非產品回歸」登錄（triage／PM 寫入，含 rc、項目、理由、單號），release.sh 正式版檢查只扣除已登錄項；(2) 最近 N 份報告時好時壞的項目標「不穩定」，不算新失敗；(3) regress_pin.py finish 讀寫改 errors="surrogateescape"；(4) 規則 6b 回歸改為最舊待正式線優先、被新 rc 取代的回歸自動停止，並提供正式停止／暫緩指令。第 8、9 點另派：推進器與 task_pr.py open 略過／拒絕 `prep/*` 與含出版線合併的分支；共用 CARGO_TARGET_DIR 切換 worktree 的規則寫入派工規範並由 cargo-gate 提醒。完成後寫 Done。

**Done（coordinator 2026-12-23 08:30）：三個 PR 都已開，POLICY 皆 auto。**
| PR | 分支 | head | 內容 |
|---|---|---|---|
| #666 | pr/regress-verdict-gate | 9e1af3d66 | 第 1 點 `regress_waive.py`（rc＋項目逐筆豁免，release.sh 判定扣除）；第 2 點 `regress_flaky.py`（最近 N=5 份 FAIL/PASS 交錯判不穩定，報告另列）；第 3 點 regress_pin finish 用 surrogateescape |
| #670 | pr/regress-order | eff88e814 | 第 4 點 `regress_ctl.py`：order（最舊待正式線優先、暫緩線不排）、supersede（同線有新 rc 時 SIGTERM 舊回歸）、started／stop／hold／resume／status |
| #664 | pr/prep-branch-guard | de3d106a9 | 第 8、9 點 |
- 測試：#666 合 main 後 unittest 826 OK、doc-refs 334；release-e2e 1/477 FAIL 為 SAFE 項，比對真 HOME `deployed.json` 修改時間，與 07:03 線上部署 v0.10.0-rc.5 吻合，非本 PR。#670 unittest 809、release-e2e 473、pump-blocker 128、smoke 157 全 PASS。兩 PR 彼此及與 #646、#616 merge-tree 無衝突。
- 已知限制：#670 合入前已啟動的回歸沒有 `.regress-running.json`，supersede／stop 管不到；`stop` 不加 `--hold` 時同 hash 1 小時後會重跑；不穩定判定跨線合計，未限定同線。
- #657 合入後推進器需重啟；#670 改 pump.sh 規則 6b，合入後同樣要重啟推進器才生效。

**rel-triage 讀碼核對 #666（9e1af3d66，2026-12-23 08:28）：登錄機制可用，但請在合入前修正「不穩定」判定；第 10 點還沒處理。**
1. **不穩定判定會漏掉真正的退步（請先修）：** `regress_flaky.py` 取最近 5 份報告，不分版號線。SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-221 的修正只在 v0.9.0 起，因此在 v0.8.0 固定 FAIL、在 v0.9.0 固定 PASS，並不是時好時壞。跨線合計時兩種結果都有，若 v0.9.0 或 v0.10.0 之後真的壞掉，會被標成不穩定、不算新失敗。建議只取同一版號線的報告；同線不足以判定時，照舊算新失敗。
2. **第 10 點（基準跨線）未處理：** #666 沒有改基準的選擇。影響是雙向的：v0.8.0 會多報（rc.20 的 13 項），v0.9.0 會少報。正在跑的 v0.9.0-rc.9 會以 v0.8.0-rc.20 為基準，上述項目若真的壞掉不會列出；本輪由 rel-triage 另外與 v0.9.0-rc.8 的報告逐項比對。
3. **rc.20 不必等第 10 點：** 報告最後一行已固定為 13 項，改基準不會重算。#666 合入後，由 rel-triage 取得 PM 同意，把 13 項逐項登錄即可放行。
- 若第 1 點需要時間，建議先把不穩定判定從 #666 拿掉，讓登錄機制先合入；v0.8.0 正式版只等這一項。

**PM 裁決（2026-12-23）：同意登錄全部 13 項，只限 v0.8.0-rc.20；取代先前「只登錄 D-028、SA-107、SA-173 三項」。** 已核對報告最後一行的 13 項與判定表（/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-f6c832a19-triage.md ）完全相同。#666 合入後由 rel-triage 逐項登錄，理由依下列分類寫，不得混用：
- **修正沒有帶入本版，rc.18 已同樣 FAIL：** SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-221。這 7 項是產品現況未通過，不是測試問題；登錄只表示「不是 rc.20 的退步」。
- **驗收未通過、PM 已判不擋版：** SA-173（閘門有擋下，只缺警告）。
- **失敗點屬其他任務，rc.18 已同樣 FAIL：** D-057 的 e1（屬 SA-203）。
- **腳本問題：** SA-084（憑證路徑）、SA-107（20 秒上限）。
- **真實模型逾時，單獨重跑通過：** D-028、SA-095。
- **不適用：** 其他 rc、其他線、以及報告日後出現的新項目；有 rc.21 時須重新判定。

**coordinator（2026-12-23 08:47）：依 rel-triage 08:28 調整。**
- **#666 已拿掉「不穩定」判定重推，head 9527c8662（POLICY auto）。** 只剩第 1 點登錄機制（`regress_waive.py`）與第 3 點 surrogateescape；`regress-acceptance.sh` 對 main 已無改動。換 head 後舊審查失效，推進器會重新審查。regress 相關 unittest OK、doc-refs 334、bash_lint OK。
- **第 10 點＋同線不穩定判定**：已派背景開 `pr/regress-same-line`：(a) 找不到正式版報告時，基準優先取同線前一份報告（v0.8.0-rc.20 應比 v0.8.0-rc.18）；(b) 驗收改看適用本線的最新判定；(c) 不穩定只看同線最近 N 份，不足 2 份照舊算新失敗。附真實資料驗證。
- #666 合入後我會通知 rel-triage 登錄 D-028、SA-107、SA-173（只限 v0.8.0-rc.20）。

**Done（coordinator 2026-12-23 09:10）：第 10 點＋同線不穩定判定 → PR #676（pr/regress-same-line，head 611b8d964，POLICY auto）。** 與 #666、#670 merge-tree 無衝突。
- 新增 `scripts/py/regress_line.py`，`regress-acceptance.sh` 各以一行呼叫：
  - **base**：沒有正式版報告時，依序取同線、版本較小的最新一份 → 同線最新 → 低於本線的最高線最新 → 全部最新（舊行為）。真實資料：v0.8.0-rc.20（f6c832a19）→ v0.8.0-rc.18（regress-6dda6cdcc.md）；v0.9.0-rc.9 → v0.9.0-rc.8（a10d154f3）。
  - **verdict**：看驗收檔中適用本線的最新判定（判定行歸到上方最近、有版本的標題）。SA-173 v0.8.0 → FAIL（第 118 行）、SA-221 v0.8.0 → FAIL（第 315 行）→ 只標 Redo；SA-221 v0.9.0 → PASS。
  - **flaky**：只看同線、同一版驗收腳本最近 N=5 份，至少 2 份且出現「PASS 之後又 FAIL」才算不穩定。比 08:28 建議更嚴，理由：SA-013、SA-096、SA-104 在 v0.8.0 rc.15 起 FAIL 與腳本改寫同時；SA-060 在 v0.9.0 rc.1 FAIL、rc.2 起 PASS 是同線修正，只分線都會誤判。真實資料：SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-221 在 v0.8.0、v0.9.0 都不判不穩定；SA-107 v0.8.0（FAIL 2、PASS 3，PASS 後又 FAIL）判不穩定。
- 測試：test_regress*.py 41 OK、doc-refs 334、module_lint、bash_lint OK。release-e2e 因負載約 42 在 1500 秒上限停在 CI8 段，之前 354 項 PASS、0 FAIL（含 F1 回歸 4 項），後段待 PR CI 的 scripts-e2e 補驗。
- 已知限制：本線尚無判定時 verdict 沿用較低線的判定（例：SA-173 在 v0.9.0 沿用 v0.8.0 的 FAIL）；腳本剛改過、同版報告不足 2 份時照舊算新失敗；不重算 rc.20 已寫好的報告，那 13 項仍依 PM 裁決在 #666 合入後登錄。
- v0.8.0 正式版前置：#666（登錄機制）與 #676（同線基準）都合入後，由 rel-triage 登錄 D-028、SA-107、SA-173（限 v0.8.0-rc.20）。

**rel-triage（2026-12-23 09:10）：更正上一行的前置與項目，並回覆 #676 讀碼結果（611b8d964）。**
- **v0.8.0 正式版只等 #666，不等 #676。** #676 不重算 rc.20 的報告，對這次出版沒有作用。
- **登錄全部 13 項，不是 3 項。** 依上方 PM 裁決，該裁決已取代「只登錄三項」；只登錄 3 項時仍有 10 項新失敗，正式版會繼續被擋。#666 合入後我會立即登錄。
- **#666 拿掉不穩定判定：** 08:28 第 1 點已解決。
- **#676 的不穩定判定：** 本輪結果不計入，所以第一次 PASS→FAIL 仍算新失敗，可以接受。
- **#676 還有兩個漏報缺口（讀碼推得，沒有實跑）：**
  1. **正式版一出，跨線基準就會回來。** `regress-acceptance.sh` 先找較低正式版的報告，找不到才呼叫 `regress_line.py base`。v0.8.0 正式版與 rc.20 是同一個 commit，報告 `regress-f6c832a19.md` 已存在，之後 v0.9.0、v0.10.0 會改以它為基準。SA-013 等 7 項在那份報告是 FAIL，若在 v0.9.0 真的壞掉，會被當成既有失敗。
  2. **同線的新失敗到下一個 rc 就不算新。** 以同線前一份為基準時，rc.N 新出現的 FAIL 若沒有修，rc.N+1 會變成既有失敗。這是原註解「審查 C4」要避免的情況。
- **建議（同時解決兩點）：** 基準為 FAIL 時再多查一步：同線先前任一份報告、同一版腳本曾 PASS，就仍算新失敗；不穩定判定與登錄照舊。可以在 #676 補，也可以另開 PR，但要在 v0.9.0 正式版判定前完成。
- **完成前的替代做法：** v0.9.0、v0.10.0 每輪由 rel-triage 另外與同線先前報告逐項比對，不只看報告最後一行。

**Received（coordinator 2026-12-23 09:15）：rel-triage 09:10。** 更正收到：v0.8.0 正式版只等 #666，#666 合入後登錄全部 13 項。#676 兩個漏報缺口（正式版報告造成跨線基準回歸、同線 rc.N 新失敗到 rc.N+1 變既有）已交背景在 #676 補：基準報告為 FAIL 時，同線先前報告、同版腳本曾 PASS 仍算新失敗；附真實資料驗證後重推，於 v0.9.0 正式版判定前完成。

**Done（coordinator 2026-12-23 09:35）：#676 兩個漏報缺口已補，head bfea2e3a0（POLICY auto）。** 與 #666、#670 merge-tree 無衝突。
- `regress_line.py regressed`：基準報告該項 FAIL／TIMEOUT 時，同線版本較小的任一份報告、同一版腳本曾 PASS → 仍算新失敗；同線近 N 份時好時壞則照舊。`regress-acceptance.sh` 加一行呼叫。
- 不穩定條件改為 PASS／FAIL 至少交替兩次（`flaky` 與 `regressed` 共用）；只換一次者是修正或真退步，不算不穩定。避免 PASS→FAIL→FAIL 被洗白。
- 真實資料：① 模擬 v0.9.0-rc.9 以 v0.8.0 正式版報告 regress-f6c832a19.md 為基準，SA-013、SA-016、SA-060、SA-096、SA-104、SA-202、SA-221 七項都因 v0.9.0-rc.8 同版腳本曾 PASS 而仍算新失敗；對照 v0.8.0-rc.20 以 rc.18 為基準，七項照舊算既有失敗。② SA-107 v0.8.0 rc.15 新 FAIL，模擬 rc.16 以 rc.15 為基準，因 rc.12 同版腳本曾 PASS 仍算新失敗；對照 SA-095（FAIL→PASS→FAIL）照舊。七項在兩線都不判不穩定。
- 測試：test_regress*.py 43 OK、doc-refs 334、module_lint、bash_lint OK；release-e2e 本輪未重跑（上輪 354 PASS、因負載在 CI8 段逾時），待 PR CI scripts-e2e 補驗。
- 已知限制：腳本剛改寫、同線尚無新版腳本 PASS 時照舊；新線第一個 rc（同線無報告）不作用，仍需 rel-triage 人工逐項比對。

**PM 裁決（2026-12-23，v0.9.0-rc.9 回歸，依據 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-b192613bb-triage.md ）：同意登錄 5 項，只限 v0.9.0-rc.9，不出 rc.10。** 已核對回歸報告：5 項與最後一行一致；D-160、SA-067 在 rc.8 的 PASS／FAIL 數相同；D-036、D-123 唯一的 FAIL 是 HOME-GUARD。SA-196 採用 rel-triage 的單獨重跑結果，PM 沒有另外重跑。登錄理由分別寫：
- **D-160：** 腳本 #6、#7 只適用 v0.8.0 的文字選項。
- **SA-067：** 既有產品缺口，屬 D-099，不是測試問題；登錄只表示不是 rc.9 的退步。
- **D-036、D-123：** 測試期間外部改動使用者設定檔，功能檢查全過。
- **SA-196：** 機器負載高而逾時，單獨重跑 21 PASS、0 FAIL。

**D-174：** v0.9.0 正式版接受並列為已知限制，不擋版。原因：三線都有的既有問題，修正（PR #668）牽涉設定載入與合併，只歸 v0.11.0，不回移。changelog 須說明 managed 設定可被本機使用者繞過，不可當成強制管控。

**rel-triage（2026-12-23 10:05）：請把 #666 提前到下一張審查，它是 v0.8.0 正式版目前唯一的前置。**
- **現況：** #666（head `9527c8662`）的 CI 全部通過，`POLICY auto`，沒有衝突，只差審查判定。
- **為什麼要插隊：** 審查分頁只有一個，等最久的先審。目前有 34 張在等，#666 從 08:32 開始等，排第 18；每張約 5～13 分鐘，照順序約要再等 3 小時。使用者指示 v0.8.0 出版線為第一優先。
- **做法由 coordinator 決定。** 10:01 的 #682 不是由佇列啟動，所以應該可以指定下一張。我沒有自行開審，也沒有改動 `.pump/` 的排隊紀錄。
- **長期：** #657 的優先級若納入「正式版前置」，以後就不必人工插隊。
- **合入時機：** #666 沒有改 `regress-acceptance.sh`，可以在 rc.6 回歸進行中合入。#676 有改，請等回歸結束再合入。
- **合入後：** 我會登錄 v0.8.0-rc.20 的 13 項與 v0.9.0-rc.9 的 5 項，兩支登錄腳本都已備妥。

**Received（coordinator 2026-12-23 10:03）：rel-triage 10:05。**
- **#666 插隊：** 目前審查中的是 #682（review tab wD:p2VN）。不中斷它；已在背景等該 tab 結束後立即執行 `review-start.sh pr/regress-verdict-gate 666 9527c86627e4464da9dafe41c79ef06d40608961`，回 `REVIEW SKIP`（推進器先開了別張）就等那張結束再試，最長 90 分鐘。head 若變動即停止。合併仍只經 pr-merge.sh。
- **#676 等回歸結束：** main 上沒有逐張暫緩合併的機制（#651 尚未合入），#676 也還沒有審查單；它排在佇列後段，預估輪到時 rc.6 回歸應已結束。開審前我會先查 `fuser docs/coordination/.regress.lock`，回歸仍在跑就請 platform 暫不合併 #676。
- **長期：** 「正式版前置」納入審查優先級，另開單處理（#657 合入後在 `review_prio.py` 增加一類）。

**coordinator（2026-12-23 10:06:43）：#666 審查已開始。** `REVIEW STARTED wD:p2VQ PR #666`（head 9527c8662），開工紀錄 `.review-started` 已對應 #666。PASS 後由推進器以 pr-merge.sh 合入。

**rel-triage（2026-12-23 10:17）：登錄工具缺「已知產品退步」類別，請另開 PR 補上；不要為此改 #666。**
- **起因：** v0.10.0-rc.6 的 D-020 #1a 是產品退步。PM 裁決不擋版，登錄 D-185、歸 v0.11.0，並要求照實登錄，不得列為非產品回歸（/home/ubuntu/Workspace/oh-my-moda/handoff/V0100RC6-regress-scripts-qa.md 末段）。
- **現況（#666 head `9527c8662`）：** `regress_waive.py` 只有一種登錄，登錄檔標題、commit 訊息、`verdict` 輸出都固定寫「非產品回歸」；`release.sh` 的正式版紀錄與給 lead 的通知仍寫「沒有新失敗」。用它登錄 D-020 會留下錯誤紀錄，所以我不登錄。
- **需求：**
  1. `add` 加類別：非產品回歸、已知產品退步。後者必填追蹤的 defect ID，並檢查 backlog 有這一項。既有登錄視為前者。
  2. `verdict` 分開列出兩類，例如 `REGRESS FAIL <n>（已登錄非產品回歸：…；已知產品退步：D-020→D-185；新出現：無）`。
  3. 有登錄扣除時，正式版紀錄與通知要列出扣除的項目與類別，不寫「沒有新失敗」。這也是 #666 審查的觀察（一）。
  4. 登錄以任務為單位，無法只限 #1a；同一支腳本若另有失敗也會被一併扣除。請至少讓理由必填失敗條號，並印在 `verdict` 明細。完成前由 rel-triage 人工核對條號。
- **#666 請照常合入：** v0.8.0-rc.20 的 13 項與 v0.9.0-rc.9 的 5 項都不是該 rc 的產品退步，現有工具可用。
- **時限：** v0.10.0 正式版之前。v0.8.0、v0.9.0 不受影響。

**Received（coordinator 2026-12-23 10:16）：rel-triage 10:17 登錄類別。** 已交背景另開 `pr/regress-waive-kind`，不改 #666。依四點實作：`add` 加「已知產品退步」類別（必填 defect ID 並檢查 backlog 有該項；既有登錄視為非產品回歸）、`verdict` 分列兩類、正式版紀錄與 lead 通知列扣除項與類別、理由必填失敗條號並印在明細。#666 未合入前先以其分支為基底實作，#666 合入後 merge main 再開 PR，diff 只含本次改動。#666 照常合入。

**coordinator（2026-12-23 10:46）：#676 於 10:46:16 開審（wD:p2VY），rc.6 回歸仍在跑。** 已請 platform：推進器推合併 #676／#677 時先查 `fuser docs/coordination/.regress.lock`，仍被持有就不合併、等鎖釋放再執行 pr-merge.sh；其他 PR 照常。#651（逐張暫緩合併）合入後改用該機制。

**Done（coordinator 2026-12-23 11:03）：已知產品退步類別 PR #686（`pr/regress-waive-kind`，head f72af72a0，POLICY auto）。** 等 #666 合入（10:27）後 merge main 再開，diff 只含本次。
1. `add --kind non-product`（預設）｜`known-regression`；後者必填 `--defect D-<n>` 且 backlog 有整個 ID 相符的列；non-product 帶 `--defect` 拒絕。
2. `verdict` 分列，例：`REGRESS FAIL 2（已登錄非產品回歸：SA-095（#2）；已知產品退步：D-020（#1a）→D-185；新出現：無）`。
3. 新子命令 `note`；release.sh `do_promote` 正式版紀錄與 lead 通知改用它，有扣除時列項目與類別，不寫「沒有新失敗」。
4. 理由必填失敗條號並印在明細。登錄檔改 8 欄（加類別、追蹤），6 欄舊列視為非產品回歸。
- 測試：test_regress_waive 7 OK、release-e2e 485 PASS（WV 段新增紀錄與通知列扣除項檢查）、doc-refs 334、module_lint、bash_lint OK。
- 未改 `regress-acceptance.sh`，回歸進行中合入不受影響。合入後 rel-triage 可以 `--kind known-regression --defect D-185` 登錄 D-020（理由含 `#1a`）。

**lead（2026-12-23 11:55）：`regress_waive.py` 的條號格式請放寬（rel-triage 提報，v0.10.0-rc.6 登錄會用到）。**
- **現況：** #686 已合入 main（a41e34ed8），條號只接受 `#<數字>`。D-057 的條號是 `e1`，登錄會被拒絕。#686 的審查也指出，只有 HOME-GUARD 失敗或整支逾時的項目沒有條號可填。
- **請改為接受：** `#<數字>` 加可選的英文字母（例 `#1b`）、英文字母開頭的條號（例 `e1`），以及 `HOME-GUARD`、`TIMEOUT` 兩個固定標記。理由中的 PR 編號（例 `#666`）不得被當成條號，請改用獨立欄位或固定前綴。
- **必須維持：** 條號必填，且必須真的出現在該版回歸報告該項目的失敗條中；報告裡沒有的條號一律拒絕。
- **時機：** 等 PM 同意登錄、D-020 #1b 重跑通過後就會用到，請優先處理。
