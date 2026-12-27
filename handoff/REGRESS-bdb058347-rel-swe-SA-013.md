**Task ID:** SA-013（REGRESS-bdb058347 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-bdb058347-triage.md）
**To:** rel-swe-SA-013
**Background:** 部署 bdb058347 後 SA-013 回歸失敗（FAIL 2：rc=2，bash 未執行，tools 清單為空；--allowed-tools / 權限規則判定失敗）。merge-platform SA-013-merge-platform.md 顯示 PR #470 已合入 main，但 regress 回歸中仍失敗，疑似後續 commit 回退或行為變更。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-SA-013`。
**相關檔案：**
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/`：--allowed-tools / --disallowed-tools 旗標處理
- `oh-my-moda/crates/oh-my-moda-config/src/tool_rules.rs`：settings allowedTools / disallowedTools 解析
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：permission_gate 權限閘門
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/SA-013-verify-fail.md，找出失敗項目與建議修正點。
3. 從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-SA-013`。
4. 調查 --allowed-tools / --disallowed-tools 旗標與權限規則判定的回歸原因，修正使 cargo check 與 cargo test 通過。
5. `git commit -m "SA-013: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-013` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。
