**Task ID:** D-131
**來源：** 任務分支 `D-131-swe-20262284` 的 PR #681 review agent FAIL（head 01498d8cff902e151468dcef7f1610f6a6523985），PR https://github.com/wusung/oh-my-moda/pull/681
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-131｜實作缺陷｜載入會話時「略過」的逃逸技能仍可用 `/skill` 執行，不符驗收「路徑逃逸被拒絕」與派工單做法 4「載入會話時略過該路徑」。重現條件:外掛有 `skills/good/SKILL.md`，另有符號連結 `skills/evil` → 外掛外含 `SKILL.md` 的目錄，以 `--plugin-dir <目錄>` 進互動模式。`layout.rs` 的 `add()` 會擋下 `evil` 並印 `Warning: skipped plugin skill`，但 `plugin/loading.rs:75-86` 因 `good` 把整個 `<外掛>/skills` 加入 `skill_manager.config.paths`；輸入 `/skill evil` 時，`slash_commands.rs:104-116` 在 `loaded_skills` 找不到就呼叫 `skills.rs:187` 的 `find_skill()`，它只看 `<路徑>/evil/SKILL.md` 的 `is_file()`（跟隨符號連結），因此載入外掛外的技能；該目錄有

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-131` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
