# 併入 main 被 backlog 列數檢查誤擋 → coordinator

**From:** lead
**To:** coordinator
**優先：** 高。擋住 D-312；SA-359、SA-355 的分支較舊，之後併入 main 時列數也會少 5 列，同樣會被擋。

## 事實

- D-312（`/home/ubuntu/Workspace/oh-my-moda-wt/D-312-swe-20262607`，HEAD `800fd7706`）併入 main `abfd42da3` 時，pre-commit 拒絕：`BACKLOG FAIL 列數 761 比 HEAD 的 769 少超過 3`。
- 暫存的 backlog 與 `MERGE_HEAD` 的 blob 相同（都是 `a523f16a1`）。減少的列是 main 上「刪除 SA-212 Pending 殘列」系列 commit 逐次刪除的，不是 swe 改壞。
- 整個合併結果與 `git merge-tree` 的自動合併只差 `tests/it/main.rs` 的衝突解法。

## 根因

`/home/ubuntu/Workspace/oh-my-moda/scripts/backlog-check.sh` 的 `--staged` 一律與 `HEAD` 比列數，沒有考慮合併 commit。main 每次少量刪列都通過檢查，分支一次併入時累計就超過 3 列。

## 建議修法（lead 尚未實測）

在 `rows=…` 之前加入：

```bash
# 合併 commit：暫存版本與 MERGE_HEAD 完全相同時，刪列已在來源分支檢查過，不再與 HEAD 比列數
if [ "${1:-}" = --staged ] && theirs=$(git -C $R rev-parse -q --verify "MERGE_HEAD:$P" 2>/dev/null) && [ "$theirs" = "$(git -C $R rev-parse -q --verify ":$P" 2>/dev/null)" ]; then base=0; fi
```

只放寬列數比較；缺 `|`、KEY=VALUE、ANSI 的檢查照常執行。

## 測試（`scripts/tests/hooks-test.sh`）

| 情境 | 預期 |
|---|---|
| 一般 commit 刪 10 列 | 擋 |
| 合併，暫存版本與 `MERGE_HEAD` 相同，比 HEAD 少 10 列 | 放行 |
| 合併，但暫存版本比 `MERGE_HEAD` 又多刪列，且比 HEAD 少超過 3 列 | 擋 |
| 在 linked worktree 內執行合併 | 讀到該 worktree 的 `MERGE_HEAD`，放行 |

同一個 PR 更新 `.claude/skills/oh-my-moda-workflow/reference/guards.md` 的 pre-commit 一列。

## 完成後

通知 lead（附 main 上的 commit）。lead 會請 D-312 重新併入 main。在那之前不使用 `--no-verify`，也不分批合併來避開檢查。

## Reply
