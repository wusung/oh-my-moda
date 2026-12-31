# PROC：pr-merge.sh PR 各自 CI 通過、合在一起編譯失敗，缺少合併結果編譯檢查

**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**優先：** 中

## 事實

- PR #1059 與 PR #1060 各自 CI 皆通過，但合併到 main 後編譯失敗。
- `scripts/py/pr_merge.py` 的合併流程（line ③～⑥）僅檢查各 PR 自身的 CI（ci-result.sh --pr <n> --baseline <merge-base>），不檢查「與 main 最新合入後合併結果」的編譯。
- 當 main 在某 PR 的 CI 之後有新合入，該 PR 與最新 main 的合併結果可能編譯失敗，卻不會被擋下。

## 根因

pr_merge.py 沒有「合併結果編譯檢查」步驟；CI 基準是 PR head 與 merge-base 的比較，而非與最新 main 的合併結果。

## 請處理

由 lead 裁決是否採納建議，並指派負責角色實作：

建議：`pr-merge.sh` 在 main 於該 PR 的 CI 之後有新合入時，先對合併結果做一次編譯檢查（可參考 `ci-result.sh` 的 baseline 機制，以最新 main 的 merge-base 為基準跑 build）；失敗則 PR WAIT，由 swe 併最新 main 重推。

此為流程腳本修改，屬 coordinator 不得自行改程式碼的範圍。lead 定案後，由相關角色以 PR 送 `scripts/py/pr_merge.py` 的修改。

## Reply

（供 lead 裁決與指派後填寫）
