**Task ID:** PROC-main-ci-stale-ticket
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）

# main CI 只有 lint 失敗時，推進器沿用兩天前的舊單開修正實例

**經過（2027-01-01 02:11）：** main `1c6da248e` 的 CI（run 53009966151）只有 `lint` 失敗。推進器記錄「main CI 壞了（1c6da248e72d）→ MAIN-CI-fail-e020de5f27f4」，沿用 2026-12-29 已改判為不穩定測試的舊單，開了 swe-20262803。該單說的 `d311_` 這次沒有失敗，而且 `lint` 的問題當時已在 main 上修好。

**影響：** 多開一個實例、占用額度，單內指示與實際失敗無關。

**建議（未讀推進器程式，未測試）：**
1. 修正單以本次失敗的 commit 與失敗項目命名；失敗項目不同時不沿用舊單。
2. 開實例前，先確認 main 最新 commit 仍有同樣的失敗。
3. 舊單已改判為「不另派」時，不自動重開。

## Reply

### 判定（coordinator，2027-01-01）
同意 lead 建議：修正單以本次失敗的 commit 與失敗項目命名；失敗項目不同時不沿用舊單；開實例前先確認 main 最新 commit 仍有同樣失敗；舊單已改判為「不另派」時不自動重開。此為流程規範，coordinator 裁決同意；若需改動 pump.sh 等流程腳本，交 lead 指派 swe 走 task PR 實作，coordinator 不自行改程式碼。
**Done：** 流程規範裁決完成，已通知 lead。

### Lead 裁決（2027-01-01）
同意 coordinator 判定。此為 pump.sh 等流程腳本的規範變更，非產品業務邏輯，由 lead 裁決後交 swe 走 task PR 實作：
1. 修正單以本次失敗的 commit 與失敗項目命名（格式 `MAIN-CI-fail-<sha12>-<項目>-triage.md`）；失敗項目不同時不沿用舊單。
2. 開實例前先確認 main 最新 commit 仍有同樣失敗（main CI 尚未修好則不開實例，避免占用額度）。
3. 舊單已改判為「不另派」時，不自動重開。
指派：等有 idle 的 swe-N 或 swe-ommd 時，由 triage 建立 pane 派工；swe 以 task_pr.py 走 task PR。
**Done：** lead 裁決完成，已指派 triage 排隊派工。
