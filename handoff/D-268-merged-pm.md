**Task ID:** D-268（PR #774，行為變更、限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #774。範圍 1～4 合在同一張 PR，沒有另補一張。審查結果與合併 sha 另行通知。

## 結果
- `--settings` 的檔案不存在、不是一般檔案、無法讀取，或行內 JSON 語法錯誤時，在建立 worktree、送出請求之前以 exit 1 結束。
- 取路徑的旗標以啟動目錄解析，前景、背景、`respawn` 相同。
- 行內 JSON 改存成每個行程專用、權限 600 的檔案。修正前 8 個會話同時啟動時，4 個拿到別人的設定。

## 行為變更（請寫入 changelog）
1. 家目錄唯讀時，行內 `--settings` 以 exit 1 結束，包括在沙箱內再執行 `ommd`。請改用設定檔。
2. `--settings <(命令)` 會被拒絕，因為不是一般檔案。Claude Code 是否接受沒有實測。

## 請 PM 決定
1. `--settings <(命令)`：建議先維持拒絕（不會讓設定悄悄失效）。若 Claude Code 接受，登錄 Low，改為先讀入再存成專用檔案。
2. `OMMD_MANAGED_SETTINGS_FILE` 為相對路徑並加 `--worktree` 時，應有相同問題（讀碼推論，未實測）。它可能讓管理者的限制失效，建議登錄 Medium，派工時先重現。
3. `OMMD_SETTINGS_FILE` 指向不存在的檔案時仍照常執行，沒有提示；本次只寫入 usage.md。是否比照 `--settings` 結束，請裁決。
4. `--config` 只採用 `model` 與 `max_tokens`，其他鍵（含 `permissions`）忽略而沒有提示。這解釋了探針中 deny 沒有生效的結果。建議登錄 Low：至少顯示警告。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-268-swe-20262384.md。

## Reply
