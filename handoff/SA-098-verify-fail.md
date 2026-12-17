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

**釐清完成：** 2026-12-17 19:19:19 PM —— dev 要做：(1) 還原 `scripts/module-baseline.json` 將 `interactive.rs::interactive_loop` 基準由 270 還原為 277，僅保留 settings.rs 1529→1519 的 baseline 下修，確保 `python3 -I scripts/py/module_lint.py` exit 0、未引入新違規（LINT_EXIT=0）；(2) 修正 `crates/oh-my-moda-config/src/settings/keybindings.rs` `modifier_flags`，將 `meta` 修飾鍵歸入 meta 旗標分支（不再映射到 alt），使 `meta+x` 與 `cmd+x` 等价；(3) 修正 `KeybindingsIndex::build` 命中保留鍵後 `continue`，略過該綁定並僅保留警告，保留鍵不得被綁定（FR-078-05 / AC-078-04）；(4) 依 REQ-078（已修訂 commit 86a0bbaf）實作 AC-078-06：`ctrl+ k`（`+` 旁有空白）先發出 `has_plus_space` 警告，隨後解析為 chord `ctrl+k`；警告必須在解析成功前發出，不可在成功解析後才不可達。dev 不做：無。REQ：oh-my-moda/docs/requirements/sa/REQ-078-keybindings.md（已修訂 commit 86a0bbaf）。
