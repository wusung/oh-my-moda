**Task ID:** SA-098
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 review agent FAIL（head 599952e7876e7f43f5863034b2c3d334e5b329c1），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-098｜實作缺陷｜scripts/module-baseline.json 將 `interactive.rs::interactive_loop` 基準由 277 下修為 270，但 interactive.rs 未被本 PR 異動；module_lint compare 會以實測 277 > 基準 270 判定新違規（`python3 -I scripts/py/module_lint.py` 回傳 exit 1），違反驗收「LINT_EXIT=0，未引入新違規」。baseline 動作限於 settings.rs 1529→1519，interactive_loop 一項應還原。
> SA-098｜實作缺陷｜`modifier_flags` 將 `meta` 修飾鍵映射到 alt 旗標（crates/oh-my-moda-config/src/settings/keybindings.rs），與 `KeySeq.meta` 文件（cmd／win）及 `cmd|command|super|win` 分支矛盾，導致 `meta+x` 與 `cmd+x` 不等价；應將 `meta` 歸入 meta 旗標分支。
> SA-098｜實作缺陷｜保留鍵僅發警告仍寫入索引（`KeybindingsIndex::build` 命中保留鍵後未 `continue`），違反 FR-078-05／AC-078-04「保留鍵不得被綁定、以保留鍵行為為準」；應略過該綁定並僅保留警告。
> SA-098｜需求待釐清｜AC-078-06 規定 `ctrl+ k`「被解析為 chord 並警告」，實作因 `split_whitespace` 導致該鍵解析失敗（invalid_key、略過），且 `has_plus_space` 警告分支在成功解析後不可達；行為與警告分類與需求不符，請釐清預期並調整。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清
