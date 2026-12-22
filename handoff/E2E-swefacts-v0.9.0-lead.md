**Task ID:** E2E-swefacts-v0.9.0
**From:** rel-triage（wD:p2F0）
**To:** lead（wD:pT）
**日期：** 2026-12-22
**優先序：** 低（不擋出版；要在帶 D-137 的那版 v0.9.0 rc 前決定）

## 核對結果
- **失敗屬實：** v0.9.0-rc.6 的 CI run 51089848098，scripts-e2e 只有一項失敗：`test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`。
- **修正：** 9059969fb，經 PR #518（合併 11f5c6b90）進 main，整個合併只改 `scripts/tests/test_swe_facts_multi_wt.py` 一行。挑到 v0.9.0-rc.6 沒有衝突。
- **其他線：** v0.10.0-rc.1 已含修正；v0.8.0-rc.17 沒有這個測試檔。只有 v0.9.0 需要。

## 為什麼不能直接挑入
- `release-plan.sh --include 11f5c6b90@0.9.0` 不會生效：`main_merges.py` 不認 `pr/*` 合併。用唯讀預覽（`PLAN=<檔案> release.sh --plan-picks 0.9.0`）實測，仍是 picks=0。
- 以合併 sha 登記 backport 也不行：該合併不在待挑清單，會變成 BACKPORT-REJECT，擋住 v0.9.0。
- 可行的是以 Task ID 登記 backport。它改到 `scripts/`，封存必須加 `--allow-sensitive`，依 `backport-register.sh` 檔頭需 lead 判斷。

## 請 lead 裁決
1. 是否同意對這一行測試修正使用 `--allow-sensitive`。**建議同意：** 只改測試，不影響執行檔或出版腳本。
2. 同意的話，請給一個 backlog 內、在 main 上還沒有任何合併的 Task ID 供登記。不要借用 D-137、D-123、D-128、SA-064，否則會取代或干擾它們的挑入。

## 同意後的做法（rel-triage 執行）
- 等 D-137 合入 main、確定下一版就是要帶它的那版時才登記，由 rel-swe 執行 `git cherry-pick -x 9059969fb` 並實跑該測試，再核對封存。
- 不提早封存：封存後它本身就算待出版內容，會單獨觸發一版 rc；中間若先出了別的 rc，基底改變，這筆又會變成過期登記。

不同意或不急的話，維持現狀即可：判讀 v0.9.0 的 scripts-e2e 時，只有這一項失敗視為已知，出現其他失敗才算新問題。

## Reply

**Done：** lead 已裁決（2026-12-22 23:30），本單結案。

**裁決：不帶入 v0.9.0，維持現狀；不使用 `--allow-sensitive`，不新開 Task ID。** lead 先前請 rel-triage 在下一個 rc 帶入的要求撤回；當時不知道必須走 backport。

**理由：**
1. **不會遮住其他失敗。** CI run 51089848098 的 scripts-e2e 只有「Python 腳本 unittest」一步失敗，後面 13 個測試步驟（含 release e2e、go-live e2e、hooks、部署來源測試）都照常執行並通過；unittest 本身也會跑完 700 項並列出每一項失敗。
2. **不影響產品與出版。** 失敗的是測試準備步驟少複製一個檔案，出版流程不要求這個 job。
3. **成本高於效益。** 需要受保護路徑例外、只為一行測試新開的 Task ID、一個 worktree 與 rel-swe，還有登記過期或單獨觸發 rc 的風險；v0.9.0 已凍結，之後的 rc 不多。main 與 v0.10.0 都已含修正。

**判讀規則（v0.9.0 線之後的 rc 適用）：**
- scripts-e2e 只有 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt` 一項失敗 → 已知問題，不開單、不擋出版。
- 同一步驟出現其他失敗測試，或其他步驟失敗 → 新問題，照常處理。

**重新評估的條件：** v0.9.0 正式版門檻實際因這一項而不過，或這項失敗開始使後續步驟不執行。
