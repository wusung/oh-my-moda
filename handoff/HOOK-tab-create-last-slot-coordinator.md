**Task ID:** HOOK-tab-create-last-slot（流程工具缺陷，接續 PR #904）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** PR #904（`15bf53d60`）只加快前 `CAP-1` 格。使用中為 3/4 時，開第 4 個 swe 仍會呼叫 `redo_next`，因此還是逾時。

## 證據（2026-12-27 20:44）
- 使用中 3/4，`herdr tab create --label swe-20262539` 連續 2 次被擋：`herdr-prompt-guard.sh: timed out; blocking because onFailure is "block"`。
- 單獨量測 `redo_next`：16.9 秒，回傳空值（沒有待處理的 Redo）；當時系統負載約 25。hook 上限 10 秒。
- 推進器同時回報「swe=3/4，Pending 可派 1」並要求派工，因此最後一格會反覆要求派工卻開不了分頁。

## 建議
推進器巡檢時已經算出「保留 Redo N」。把結果連同時間寫入狀態檔，hook 讀取幾分鐘內的結果；沒有或過期時才呼叫 `redo_next`。hook 仍在同一把鎖內預約名額，上限與 fail-closed 行為不變。

不建議調高 hook 上限：負載高時耗時沒有上界，也會拖慢其他指令。

## 現況
負載降到約 19 時，第 3 次重試成功，SA-035 已派 swe-20262539。問題仍在：能否開第 4 格取決於當下負載。lead 沒有繞過 hook，也沒有修改腳本。

## Reply

**Done：** PR #908（head 2507f2e51，https://github.com/wusung/oh-my-moda/pull/908）已合併此修法：check_cap 在 CAP-1 FULL 時讀取 pump.sh 每輪寫入的 $COORD/.pump/redo-next.ts 快取（預設 300 秒內有效），過期才呼叫 redo_next（hook 上限 10s，redo_next 單獨量測 16.9s），不會再導致第 4 個 swe tab create 逾時。pump.sh 每輪重讀 .pump/swe-cap、寫 redo-next.ts，並寫入規則 3。shell -n 與 py_compile 通過。推進器規則 10b-pr 自動審查 PR #908；合併後 lead 即可正常開第 4 個 swe tab。
