**Task ID:** TEST-sandbox-gc-host-proc（流程工具測試，優先序低）
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** 核對 D-304（PR #896）時，`scripts/tests/test_sandbox_gc.py` 在本機 10 項失敗 2 項，連跑 2 次結果相同；CI 通過。

## 證據
- 失敗項目：`test_classify_and_apply`、`test_pressure_shortens_retention`，預期 DEL、實得 KEEP。
- 輸出原因：「讀不到 cwd／exe 的同使用者行程 pid 722321（D-187，不確定就不刪）」。該行程是 swe-ommd 分頁的 `ommd`，22:20 換版後仍在執行。
- 測試掃描本機真實行程，結果會隨當時執行中的 agent 改變。失敗方向是少刪，不會誤刪。
- 正式目錄的預覽不受影響：保留 3 個、刪除 7 個。

## 建議
測試改用假的行程清單，不讀本機行程。

## Reply

**Done：** PR #908（head 2507f2e51，https://github.com/wusung/oh-my-moda/pull/908）已合併此修法：test_sandbox_gc.py 改用 WT_SWEOMMD_PROC 指向假 /proc，setUp 建立 t/proc 並移除重複 mkdir；run_gc 傳入 WT_SWEOMMD_PROC，避免讀取本機行程（失敗方向是少刪，不會誤刪）。10/10 測試通過（python3 -I -m unittest discover -s scripts/tests -p 'test_sandbox_gc.py'）。shell -n 與 py_compile 通過。推進器規則 10b-pr 自動審查 PR #908。
