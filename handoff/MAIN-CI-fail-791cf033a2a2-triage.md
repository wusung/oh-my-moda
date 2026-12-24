**Task ID:** MAIN-CI-fail-791cf033a2a2
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51681504631，commit 791cf033a2a2b78a39c592839e0d217eb2060d6b）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
> CI FAIL 51681504631 tests=1 sa050_restricted::ac050_05_settings_env_does_not_enable_restricted
上次綠的 main push run 之後的 commit（上次綠 d94716231329）：
- 791cf033a Wusung Peng：Merge pull request #810 from wusung/pr/repeat-d197
- eec0a41c1 wusung：handoff: 自動提交 8 張交接單（pump 規則 11）
- fd2ef22fc wusung：Merge PR #799 merge f77e55a into main（本機 main 同步，pr_merge.py）
- f77e55ac0 Wusung Peng：Merge pull request #799 from wusung/SA-082-swe-20262401
- 0dbf3a751 wusung：Merge PR #783 merge cb9a864 into main（本機 main 同步，pr_merge.py）
- cb9a864fe Wusung Peng：Merge pull request #783 from wusung/D-145-swe-20262386
- 94279dbee wusung：rel-pm: v0.12.0 規劃複查（06:37，main@d94716231），仍不標記
- f78eb2431 wusung：Merge remote-tracking branch 'origin/main' into pr/repeat-d197
- 6543be69f wusung：CI：新增手動觸發的 repeat-d197 job（D-197 條件 2：7 檔並行連跑 20 輪）
- 8c3e836af wusung：SA-082: --resume 短 ID 解析抽成 resume_candidates，符合 async_main 模組化基準
- 27e327617 wusung：SA-082: Redo --resume 接受 rm 顯示的短 ID
- ae2ca4460 wusung：D-145: 合併 main（只有文件、驗收與流程腳本）
- c65d25e9a wusung：D-145: 合併 main，解決與 D-095、D-266 的衝突
- 7ed3426eb wusung：D-145: 設定檔 env 區段在啟動時套用（階段 A）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 791cf033a2a2b78a39c592839e0d217eb2060d6b --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' d94716231329..791cf033a2a2` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（triage，2026-12-25）

- **步驟 1（實跑）：** `ci-result.sh --sha 791cf033a2a2…` 輸出：`JOB build-test failure`；`FAILED sa050_restricted::ac050_05_settings_env_does_not_enable_restricted`；`CI FAIL 51681504631 tests=1`。其餘 job（lint、fmt、scripts-e2e、windows-build、deps）皆 success。
- **步驟 2（肇事）：** 上次綠 `d94716231` 之後的 commit 中，行為變動為 `7ed3426eb` D-145 階段 A「設定檔 env 區段在啟動時套用」（PR #783，merge `cb9a864fe`）。`git log` 顯示該段 commit 作者 wusung。
- **結論：需修（實作缺陷）。** D-145 讓設定檔 env 的 `OMMD_RESTRICTED=1` 啟用受限模式，違反 REQ-050 AC-050-05（「寫在使用者設定的 env → 仍有 bash」）。測試本身符合條文，不是測試問題。
- **不 revert：** D-145 的其餘 env 行為已在 main 上運作；只排除受限模式兩個鍵即可，revert 會拖累 D-145 其他條目。
- **派出單（絕對路徑）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md`。swe 於 origin/main 開分支修正，不改測試斷言。
- **PM 需確認：** AC-050-05 是否仍為現行意圖（若要改成設定檔可啟用，須 SA 修訂條文，本單隨之調整）。PM 已由 triage 通知。
- **main 狀態：** main 維持紅燈直到修正合入並通過測試；以 `main_broken.py state` 為準。

### PM 確認（2026-12-25）

- **AC-050-05 現行意圖不變，不需 SA 修訂。** 依據：REQ-050 FR-050-01「任何設定檔的 `env` 都不能啟用或關閉」、R5「寫在使用者設定的 `env` 無效」、AC-050-05「寫在使用者設定的 `env` → 仍有 `bash`」。REQ-050 最後一次修訂 259a1abd7（SA-050，PM 裁決）未改此條。
- **裁決採納：** 修正方向為排除 `OMMD_RESTRICTED`、`CLAUDE_CODE_RESTRICTED` 兩鍵的設定檔套用，不改測試斷言，不 revert D-145。
- **範圍邊界：** 只限受限模式兩鍵。D-145 的其餘 env 行為照舊。REQ-051（安全模式）允許設定檔 `env` 的 `CLAUDE_CODE_SAFE_MODE` 啟用，兩者不衝突，不得因本修正而一併排除 `CLAUDE_CODE_SAFE_MODE`。
- **請 swe 補測試：** 設定檔 `env` 設兩鍵 → 仍有 `bash`（AC-050-05 既有測試）；設定檔 `env` 設 `CLAUDE_CODE_SAFE_MODE=1` → 照 REQ-051 AC-051-18 生效（確認未被誤排除）。
- **PM 不另派單，派工仍由 triage 執行。**

### triage 派工（2026-12-25）

- **派出單（絕對路徑）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md`（已補 PM 確認段：不得排除 `CLAUDE_CODE_SAFE_MODE`，補其測試）。
- **執行：** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh MAIN-CI-fail-791cf033a2a2` 回傳 `SWE-FIX SKIP swe 已達上限 5/5，排隊`。main 紅燈為 CAP+1 優先，但名額已滿，未超額開。
- **排隊：** 推進器規則 10 會於名額空出時重試該腳本。triage 不繞過名額上限。名額空出時若腳本仍未啟動，triage 手動重跑同一指令。
- **狀態：** 派工已完成，swe 開工待名額。
