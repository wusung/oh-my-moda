**Task ID:** SA-307
**PR:** #1015 https://github.com/wusung/oh-my-moda/pull/1015
**分支：** SA-307-swe-20262666
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-307-swe-20262666
**Head：** 8d58a5df4f6019c1a1ee2380450323dc59e6d731
**標題：** 設定檔的權限模式無效時只退回該鍵，規則照常採用
**開立：** task_pr.py 2026-12-30 06:17:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-307 第 2 批，REQ-289 FR-289-02、AC-289-03）

設定檔的 `permissions.defaultMode` 寫錯時，現在只有這個鍵退回 `default`，與 Claude Code 相同。以前整個 `permissions` 區段視為解析失敗，所有需要權限的呼叫都被拒絕。

- 同檔的 `allow`、`deny`、`ask` 與其他設定照常採用，stderr 警告一行並列出可用的值。
- 不會改用較低層的模式：專案層或 managed 寫錯時是 `default`，不是使用者層的 `bypassPermissions`。
- `ommd doctor` 新增 `Invalid settings` 一段，列出檔案、鍵名與原因。其他解析失敗的設定也移到這一段；沒有問題時不顯示。

## 行為變更（需列入 v0.12.0 changelog）

- 模式寫錯的設定檔不再讓所有呼叫被拒絕，改以 `default` 模式執行。原本寫的若是 `plan`、`dontAsk` 等較嚴格的模式，修正前會以較寬鬆的 `default` 執行，請留意警告。
- `allow`、`deny` 等其他鍵型別錯誤時不變，仍然拒絕所有需要權限的呼叫。

## 不在本次

stream-json `init` 的 `permissionMode` 屬 SA-031。

## 測試（GitHub Actions）

- 單元測試：無效值的種類、同檔規則、各層優先序、managed 檔、其他鍵仍拒絕。
- 端到端 `sa307_`：以模型要求的命令是否執行判斷 allow、deny 與模式；`ommd doctor` 的輸出。
- 既有測試：`permissions_noninteractive`、`d161_`、`doctor`、`d177_`、`d201_`、`sa334_`、`sa355_`、`d114_dialog`。
- 端到端與既有測試在 `27ff8591d` 上通過。該次有 1 項既有單元測試失敗，因為它用無效的模式代表「整個區段無法解析」；改用型別錯誤的 `deny` 後，最終 commit 重跑了 config 的 `permission_mode`、`settings::`、`sa307_`、`permission`，全部通過。之後只改測試檔。
- 驗收腳本 `SA-255.sh` 以無效的模式產生警告，比對文字已更新；沒有實際執行，候選版部署後由 qa 跑。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1015 71a83a1dd884daca46df8b97af571967f1f5693c（pr_merge.py）
