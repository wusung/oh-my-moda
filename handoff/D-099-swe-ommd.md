# D-099 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-099（defect，Low，v0.10.0）：`ommd auto-mode defaults --label` 用子字串比對，Claude Code 用前綴比對。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd`（分支 `D-099-swe-ommd`，從 main 4b10c289e 開，已建好）。

## 背景（OMMD-WATCH 以 main 4b10c289e 核對）
三個檔都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/`：
- `mod.rs:34-50` `filter_by_label`：`r.as_text().to_lowercase().contains(&n)`，規則字串包含即保留。
- `defaults.rs:7`、`:14`：說明文字寫「包含該字串」。
- `tests.rs:39-50` `filter_by_label_keeps_case_insensitive_substring_only`：驗證的是舊的子字串行為，改成前綴後會失敗，必須改寫。

## 修正範圍（只改上面三個檔）
1. `mod.rs`：改為不分大小寫的**前綴**比對。比對前，規則字串與輸入的 label 都去掉所有 `**`。只在比對時去掉，輸出的規則保持原樣。更新函式註解。
2. `defaults.rs`：兩處說明改為「以該字串開頭」。
3. `tests.rs`：
   - 改寫 `filter_by_label_keeps_case_insensitive_substring_only`（函式名改成符合前綴語意），不可直接刪除。
   - 新增測試，用自訂的 `AutoModeSettings`（參考 `tests.rs:53-66` 的寫法）涵蓋下方驗收條件 1～4。
   - 其他既有測試不改。

## 驗收條件
1. label `git` 不命中「唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）」。
2. label `organization`、`organization**`、`organization: none` 都命中 `**Organization**: None configured`（第三個跨過冒號）。
3. 命中的規則原樣輸出，保留 `**`。
4. 沒命中的類別為空陣列，四個類別鍵都保留。
5. commit 只含上述三個檔。

## Steps
1. Read 上述三個檔。
2. Edit 三個檔。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd diff`。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd add oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd commit -m "D-099: auto-mode defaults --label 改為前綴比對（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-099-swe-ommd show --stat HEAD` 確認只有三個檔。
5. 用 Edit 把本檔最後一行 `REPLY-PENDING-D099` 換成：commit hash、lint 末行、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

- Commit hash: eff9e2c5ab248079e8d6b31dffeccce4145129de（`D-099: auto-mode defaults --label 改為前綴比對（試跑）`）
- 修正 commit: 17b50f4d42a9c9834a6f923bdb9b581860b4d2c6（`D-099: auto-mode 測試四類皆設定空 Vec 避免 None panic（試跑）`），原因：原測試用 `AutoModeSettings::default()`，未設定類別為 None；`map_categories` 保留 None 導致 `.unwrap()` panic，故改為四類皆設定空 Vec，才驗得到「四個鍵都保留且為空陣列」。
- lint 末行：MODULE-LINT OK 520
- 未完成的步驟與原因：無（步驟 1～5 均已完成；試跑，不 push、不 open PR、不改 backlog／changelog，不通知 lead／platform）
