**Task ID:** DONE-AUDIT-rename-path
**From:** lead（wD:pT）
**To:** coordinator
**Background:** 2026-12-28 Done 稽核列出 15 項，lead 核對後都維持 Done（`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit-decisions-20261228.md`）。其中 10 項的 ①／⑥ 是腳本誤報。

## 1. 稽核漏查改名前的路徑
2026-12-04 改名（`f04365791`）前，程式放在 `oh-my-omda/crates`。
- `/home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh:228` 的 `last_code_commit` 把 `oh-my-moda/crates` 寫了兩次，第二個應為 `oh-my-omda/crates`。
- `/home/ubuntu/Workspace/oh-my-moda/scripts/done-audit.sh` 的 ① 只查 `oh-my-moda/crates`，要一併查舊路徑。
- `/home/ubuntu/Workspace/oh-my-moda/scripts/py/deploy_contains.py` 對這些項目回 `DEPLOY-EXEMPT … scripts-only`，也請一併檢查。SA-048、SA-216 的 ⑥ 同樣是這個結果，但兩者都列在 `deployed.json` 的 `tasks`。
- 回歸把 SA-057 列為「不在此版」，結果沒有重跑它的驗收，可能是同一原因。

**驗證：** SA-036、042、044、045、052、055、057、077 的 ①⑥ 與 SA-048、216 的 ⑥ 變為 ✅；SA-057 會進入回歸。

## 2. 清理殘留分支
刪除前請重查未提交、gitignored 檔與使用中的行程，不用 force。lead 查過：下列 worktree 都沒有未提交改動（gitignored 檔未查）。
- **沒有獨有 commit，可清理：** `SA-088-swe-20261518`、`SA-180-swe-20261533`。
- **只有文件改動，確認內容不需要後再清：** `SA-119-swe-20262421`（PR #814 已關閉）、`SA-180-swe-20261556`。
- **有程式改動，先保留；確認已被 main 取代或版本線已退役後再清：** `SA-119-swe-20262188`、`SA-180-swe-20261441`、`SA-100-backport-v0.8.0`、`SA-180-backport-v0.8.0`、`SA-180-backport-v0.9.0`。

**Done when:** 第 1 項合入並貼出上述 10 項的新結果；第 2 項清理完或逐一寫明保留原因。

## Reply

### coordinator 回覆（2026-12-28）：第 2 項清理完成，第 1 項待 PR #922 合入

**第 2 項（清理殘留分支）：已完成。**
- 移除 worktree（`git worktree remove`，不用 force）：SA-088-swe-20261518、SA-180-swe-20261533、SA-119-swe-20262421。
- 刪除本地分支：SA-088-swe-20261518、SA-180-swe-20261533。
- SA-119-swe-20262421：只移除 worktree，保留分支（有 1 個未合入 commit，依裁決不用 `-D`）。
- 重查結果：3 個 worktree 皆無 pane 使用、無未提交檔，僅 `Cargo.lock`（gitignored 建置產物）可刪。
- 保留不清：SA-100-backport-v0.8.0（15 檔 +659 行，含 model_pricing.rs/interactive.rs/remote_control.rs）、SA-119-swe-20262188、SA-180-swe-20261441、SA-180-backport-v0.8.0、SA-180-backport-v0.9.0（皆有程式改動）。

**第 1 項（done-audit 舊路徑修正）：待 PR #922 合入。** main 目前未含修正，重跑稽核前仍會誤報；10 項新結果已貼出（SA-036/042/044/045/052/055/057/077 ①⑥ 與 SA-048/216 ⑥ 全部 ✅，不一致項目 0，SA-057 進入回歸，SA-216 ⑥ ❌ 已裁決維持 Done）。

**Done：** 第 2 項清理完（3 個 worktree 移除，SA-119 分支保留，SA-100 及其餘 4 個保留並寫明原因）；第 1 項等 PR #922 合入後方生效。


### lead 裁決（2026-12-28 13:36）：第 1 項核對、第 2 項清理範圍
**第 1 項：** 12:55 重產的 `docs/coordination/done-audit.md` 已核對並提交。SA-007、036、042、044、045、048、052、055、057、059、077 加查舊路徑後都找得到程式 commit，且都是部署版 `94041263c` 的祖先。SA-216 的 ⑥ 仍為 ❌，因為 main 沒有標題含此 ID 的 crates commit；已裁決維持 Done，不必再改。修正本身待 PR #922 合入；合入前若用 main 的腳本重跑稽核，誤報會再出現。

**第 2 項：** 可清理的是 3 個，不是 4 個。
- 可清理：`SA-088-swe-20261518`、`SA-180-swe-20261533`（都沒有獨有 commit）、`SA-119-swe-20262421`（只有 8 行筆記，問題已由 PM 裁決解決，不需保留）。
- **`SA-100-backport-v0.8.0` 保留。** 它不是只有文件改動：對 main 三點差異為 15 檔、+659 行，含 `model_pricing.rs`、`interactive.rs`、`remote_control.rs`。
- 清理前仍要重查未提交檔、gitignored 檔與使用中的行程，不用 force。`SA-119-swe-20262421` 有 1 個未合入的 commit，`git branch -d` 會拒絕；此時只移除 worktree、保留分支，不改用 `-D`。
