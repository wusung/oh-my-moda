**Task ID:** D-427
**From:** lead（rel-triage 代擬，2027-01-01）　**To:** swe（待 lead 指派；建議併給 D-372 的後續單）
**優先度：** Low（backlog 現為 Medium；查證後不是現存缺陷，建議 PM 調整或結案）

# `--safe-mode` 下的技能叫用：查證結果與回歸測試

## 查證結果：缺陷不成立

部署版 `fe8bb5a39`，隔離 HOME、127.0.0.1 stub、假金鑰。以請求內是否含技能標記字串判定，每列的對照只差 `--safe-mode`。

| 入口（`-p` 與互動） | 對照 | `--safe-mode` |
|---|---|---|
| `/<名稱>` | 內文送出 | 未送出（`-p` 原字串送出，互動回 `Unknown command`） |
| `Skill` 工具 | 內文送出 | 工具不存在 |
| `/skill load` 後叫用（僅互動；`-p` 不支援） | 內文送出 | `skill not found` |
| 子代理預載 | 內文送出 | 代理未載入，內文未送出 |

來源含 `skills.paths`（使用者、專案設定）、`~/.claude/skills`、`.claude/skills`；`-p` 的 `/<名稱>` 另測 `--plugin-dir` 外掛、`~/.claude/commands`、`--settings` 與 managed 的 `skills.paths`、以環境變數或設定 `env` 啟用 safe mode。

**原讀碼漏掉的一點：** `oh-my-moda-config/src/settings/safe_mode.rs` 的 `DISABLED_EVERYWHERE` 含 `skills`，所以 safe mode 下 `skills.paths` 為空。

**證據：** `/home/ubuntu/ommd-sandbox/d427-probe-021749/out/`（`summary.txt`、`summary-extra.txt`；沙盒可能被定期清掉）。

## 不派產品修正

## 回歸測試（要派時才做）

**前置：D-372（PR #1141）與 D-413 都合入 main。** 2027-01-01 兩者都未合入、未部署。

- D-372 在 safe mode 保留 `Skill` 工具，拿掉目前擋住它的一道防線（`cli/src/tools.rs` 的 `apply_skill_flags`），改由 `tool/skill/binding.rs` 的 `load_skill_catalog` 提早返回。
- D-413 讓已登記的技能改走同一套展開流程（`slash_commands/top_level_skill.rs`）。

**閘門只用一處：** D-372 在 `load_skill_catalog` 的 safe mode 判斷，不要另寫一份。`skills.paths` 與外掛的已登記路徑不經目錄，由設定移除與不載入外掛擋住。

**測試**（放 `cli/tests/it/d427_safe_mode_skills.rs`，依字母序登記到 `main.rs`；每列附只差 `--safe-mode` 的對照，對照須含標記字串）：

1. `/<名稱>`：`skills.paths`、使用者、專案、`--plugin-dir` 外掛各一例。
2. `Skill` 工具叫用上述技能：回 `Unknown skill: <名>`（FR-051-10、AC-051-19）。
3. 子代理預載：內文不在任何請求。
4. 內建技能在 safe mode 照常可叫用（backlog 驗收列有此項，本次**未實測**）。

限制：本機不跑 `cargo test`、`cargo build`；用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d427_`（項數大於 0）；隔離 HOME、假金鑰；不放寬既有斷言。

## 請 PM 判斷（不擋本單）

safe mode 的 `-p` 把 `/<技能名>` 原字串送給模型，是否符合「叫用時視為不存在」。一般模式下不存在的名稱也是原樣送出；CC 在此情況未實測。

## 未測

D-413、D-372 分支的行為；已安裝（非 `--plugin-dir`）外掛（只讀碼）；remote-control、`--bg`；恢復一個歷史中已含技能內文的會話。

## Reply

### Lead 結案（2027-01-01）
PM 已判定 D-427 作廢（實測不成立，commit 44c23ceb60）。查證結果：缺陷不成立，不派產品修正；回歸測試（d427_safe_mode_skills.rs）保留在本單但不派工，待 D-372（PR #1141）與 D-413 都合入 main 後再評估是否需要。已通知 PM 回應「請 PM 判斷」一項（safe mode 下 `-p /<技能名>` 原字串送模型是否視為不存在）。
**Done：** D-427 作廢，單結案（不另派）。
