**Task ID:** SA-030
**PR:** #1035 https://github.com/wusung/oh-my-moda/pull/1035
**分支：** SA-030-swe-20262692
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262692
**Head：** ba02026548c7cacc746d42ae716cca103d86df52
**標題：** 新增 --system-prompt 與 --system-prompt-file，取代整個系統提示
**開立：** task_pr.py 2026-12-30 14:00:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-030
分支: SA-030-swe-20262692
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262692
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-swe-20262692.md

## 範圍

REQ-030 第 2 部分（取代旗標）。第 1 部分（附加旗標）已由 #998 合入。

## 改動

- **`--system-prompt <文字>`、`--system-prompt-file <路徑>`：** 取代整個系統提示，優先於 `--agent`；`-p` 與互動模式都適用。兩者併用時檔案內容在前。空檔案代表取代成空，不送 system 段。檔案不存在或讀不到時以結束碼 1 結束，不送請求。
- **取代時的其他內容：** 專案指示檔、技能清單、環境資訊、MCP 說明與輸出風格改放第一則使用者訊息（`<system-reminder>`）。每次請求都插入，不寫入會話紀錄；壓縮後會用重新載入的指示檔。git 狀態不送。
- **`--bare` 併用：** 只送取代文字，不送上述內容。
- **子代理：** 沿用自己的系統提示，不受取代影響。
- 四個旗標重複指定時，各自採用最後一個。
- `docs/usage.md` 補上說明，標為 v0.12.0 起。

沒有使用取代旗標時，請求內容不變。

## 已知限制

- 取代後不再有內建的工具與安全指引（已寫入使用說明）。
- `--system-prompt-file` 不列在 `--help` 的旗標清單，只在 `--bare` 說明中提到，與 Claude Code 相同。

## 測試（GitHub Actions）

| 測試 | commit | 結果 |
|---|---|---|
| `oh-my-moda-cli sa030_` | `ba0202654`（本 PR 的 head） | 22 過、0 失敗（run 52687898950） |
| `oh-my-moda-agent --lib` | `ba0202654` | 1375 過、0 失敗（run 52688369882） |
| `oh-my-moda-cli sa202` | `ba0202654` | 4 過、0 失敗（run 52688926943） |
| `oh-my-moda-cli sa351_` | `ba0202654` | 13 過、0 失敗（run 52689419800） |
| `oh-my-moda-cli sa347_` | `ba0202654` | 66 過、0 失敗（run 52689914792） |
| `oh-my-moda-cli sa035` | `ba0202654` | 55 過、0 失敗（run 52690472063） |
| `oh-my-moda-cli --lib` | `9a2ca8b59` | 274 過、0 失敗（run 52681528268） |

`9a2ca8b59` 之後，cli 的產品碼只有 `interactive.rs` 兩行合成一行，行為不變。`oh-my-moda-cli` 整合測試整套沒有另外跑，由本 PR 的 CI 執行。

`70fc091d6` 上 `sa030_` 曾有 1 項失敗（run 52686429324）：測試用的 repo 沒有 commit，`ba0202654` 已修正。更早的 `a11da3bc2`、`1cf03789d` 測試檔編譯不過，已重寫。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1035 6e542aee6d807b1dcf813aec63a557185c7fc69f（pr_merge.py）
