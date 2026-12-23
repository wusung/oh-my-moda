**Task ID:** D-195
**PR:** #703 https://github.com/wusung/oh-my-moda/pull/703
**分支：** D-195-swe-20262318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-195-swe-20262318
**Head：** bb3c36a9bd4f673bd3f9ccae7ccc17c22b7140d8
**標題：** D-195: 會話名稱移到上分隔線右端
**開立：** task_pr.py 2026-12-23 13:57:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
會話名稱改顯示在輸入框上分隔線右端，輸入列固定為 `❯ `，與 Claude Code 一致（REQ-207 FR-207-15、AC-207-16）。

**判讀腳本合入前不得部署**：現行 `scripts/py/ommd_screen.py` 只認整列 `─` 的分隔線，新版面閒置時會被判為 `working`。

修正前：
```
────────────────────────────────────────────────
[gamma] ❯ 
────────────────────────────────────────────────
```
修正後：
```
──────────────────────────────────────── gamma ─
❯ 
────────────────────────────────────────────────
```

## 改動
- 名稱與提示符分開傳入 `show_prompt()`；上分隔線由新的純函式 `bottom_bar/divider.rs` 組成。名稱先去除控制序列與換行，過長時以 `…` 截斷，總寬等於終端寬度。
- 啟動時以 `--resume`／`--continue` 接續具名會話，也顯示已存的名稱。
- 縮放重排的列數改為逐字計算，避免全形字跨欄界時留下舊分隔線。
- `SA-210.sh`、`D-022.sh` 依版本選擇期待的版面；`D-022.sh` 1c 等不到提示符時現在會報 FAIL（原本失敗分支被寫進註解）。

## 測試
- `cargo check --workspace --tests` 通過；`cargo test` 全部 crate 共 2995 項通過、0 失敗（合併 main 前）。合併 main 後重跑 check 與底部區、會話名稱相關測試，皆通過。
- 新增 `tests/d195_name_on_divider.rs`（tmux 畫面，10 項）：修正前 9 項失敗，修正後連跑 5 次全過。
- `D-022.sh` 在本分支與 v0.10.0-rc.6 皆通過。`SA-210.sh` 只有第 12 項（左右鍵移動游標）失敗，rc.6 也相同。

## 未涵蓋
main 沒有 `/rename`（SA-115 未實作），AC-207-16 的該項未驗。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #703 4456d9e4d5a052a8b7ad23351a52a21e0d9dd003（pr_merge.py）
