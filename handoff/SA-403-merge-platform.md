**Task ID:** SA-403
**PR:** #1041 https://github.com/wusung/oh-my-moda/pull/1041
**分支：** SA-403-swe-20262702
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-403-swe-20262702
**Head：** 190882f29d1607d79ffd6ce0203a92db75123aae
**標題：** managed 設定的組織指示與啟動公告（claudeMd、companyAnnouncements）
**開立：** task_pr.py 2026-12-30 17:47:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-403
分支: SA-403-swe-20262702
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-403-swe-20262702
交接單與審查紀錄: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-403-swe-20262702.md

## 行為變更（REQ-340 第 2 批，FR-340-01、02）

- `claudeMd`：managed 設定可寫入給模型的組織指示，排在使用者與專案的指示檔之前。其他設定層的 `claudeMd` 不生效。`--safe-mode` 與 `--bare` 不載入。
- `companyAnnouncements`：互動模式啟動時顯示一則公告。第一次固定是第一則，之後隨機。`-p` 不顯示。`--safe-mode` 只用 managed 的公告。

版本閘（FR-340-03～05）已由 PR #995 完成，這次沒有改。

## 改動

- `oh-my-moda-config`：新增 `managed_claude_md.rs`、`company_announcements.rs`。
- `oh-my-moda-agent/src/claude_md.rs`：載入 managed 的 `claudeMd`。
- `oh-my-moda-cli/src/interactive/announcement.rs`：挑選與顯示公告。
- `docs/usage.md`、`docs/notes/swe/SA-403.md`。

## 測試（GitHub Actions，都在 `190882f29`）

| 範圍 | 結果 |
|---|---|
| `oh-my-moda-config --lib` | 1239 過，0 失敗，2 略過（run 52722307469） |
| `sa403_` | 16 過，0 失敗（run 52722000339） |
| `oh-my-moda-agent --lib` | 1381 過，0 失敗（run 52722714626） |
| `sa182_` | 23 過，0 失敗（run 52723038829） |
| `sa349_` | 7 過，0 失敗（run 52723417327） |

過程中的失敗：config `--lib` 在 `ee7b572fc` 失敗 3 項（run 52720824965），原因是新的單元測試修改環境變數而互相干擾；已改成不碰環境變數。`oh-my-moda-cli` 的執行檔單元測試（公告挑選）由本 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1041 36d4d1c8c4be842e82a6500c6056e9980596887f（pr_merge.py）
