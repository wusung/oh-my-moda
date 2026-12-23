**Task ID:** D-140
**PR:** #684 https://github.com/wusung/oh-my-moda/pull/684
**分支：** D-140-swe-20262293
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-140-swe-20262293
**Head：** 35072676eea63d7551827d7dca9f67f2f0386057
**標題：** D-140: acceptEdits 自動放行的檔案指令不得夾帶其他命令
**開立：** task_pr.py 2026-12-23 09:55:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-140
**分支：** D-140-swe-20262293
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-140-swe-20262293
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-140-swe-20262293.md

acceptEdits 會自動放行工作目錄內的檔案指令（`touch`、`cp`、`sed` 等），但原本的判斷可被繞過，讓放行的指令夾帶其他命令，或讀寫工作目錄外的檔案。本 PR 讓無法確定安全的寫法改走核准流程，`-p` 則拒絕。

## 行為變更

不再自動放行：

- 雙引號內有 `$` 或反引號。
- 指令名稱含 `/`，或依 PATH 找到的執行檔在工作目錄（含 `--add-dir`）內，或找不到。`sh` 本身也套用同一檢查。
- sed 腳本含執行命令或讀寫檔案的指令、使用腳本檔、備份字尾含路徑，或有掃描器看不懂的寫法。

放寬一項：引號內的 `*`、`?`、`[`、`~` 視為一般文字，例如 `sed -i 's/[0-9]*/x/' f` 不再多問一次。

## 改動

- `bash_words.rs`：新的斷詞模組，保留每一段的引號種類；看不懂的語法回「無法分類」。D-172 會在此擴充。
- `command_path.rs`：依 PATH 判斷指令由哪裡提供，供 D-172 共用。
- `permission/sed.rs`、`permission/sed/script.rs`：sed 選項解析與腳本掃描器，只接受確認安全的指令。
- `permission/fs_command.rs`：改用上述模組；D-134 的符號連結與範圍判斷不變。
- `tokenize_bash()` 與 `safety_refusal.rs` 的行為不變，避免改到安全拒絕清單的比對結果。
- 既有測試只改輔助函式 `toks()` 的型別，沒有改斷言。

## 驗證

- 新整合測試 `d140_accept_edits_exec` 5 項：修正前全部失敗，修正後全部通過。
- 斷詞的單元測試與真的 `bash`、`sh` 對照。
- `cargo check --workspace --tests` 通過，`module_lint.py` 通過。
- `cargo test --workspace --no-fail-fast`：2761 passed、1 failed、4 ignored。失敗的是 `oh-my-moda-agent` 的 `output_is_unchanged_without_rules`，為已知的測試互擾（D-182 處理），本 PR 沒有改該 crate；單獨跑 10 次全過，整組再跑 5 次有 1 次重現。

## 驗收條件

- 負例（展開、指令路徑、PATH、sed 各類寫法、備份字尾）都不執行，工作目錄內外沒有新檔。
- 正例 `touch m1`、`touch '$x'`、`sed -i 's/[0-9]*/x/' f` 照常放行。

## Commit

```
35072676e D-140: 併入 main（含 #679 的測試編譯修正）
c17c39f13 D-140: acceptEdits 自動放行的檔案指令不得夾帶其他命令
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #684 e403e8adf560b208529024ad6b784eaa87c83003（pr_merge.py）
