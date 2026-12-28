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
