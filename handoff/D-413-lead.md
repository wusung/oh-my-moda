**Task ID:** D-413
**From:** lead　**To:** swe-20262796（`wD:p43R`）
**執行者：swe-20262796**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796`（以下簡稱 `<wt>`）
**優先度：** High，安全；D-405 C2 送審後接著做，優先於 SA-437

# 使用者叫用技能時不再直接執行腳本

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-413 定稿」一節（改法、測試表、受影響的既有測試、commit 分法）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-007-skills.md` 的「附腳本的技能不直接執行」一節。
- 重現：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/out-main.gb696c428b/skill-locks.txt`。
- 使用說明要改的位置與建議文字：`/home/ubuntu/Workspace/oh-my-moda/docs/notes/changelog-drafts/v012-20270101.md`（rel-pm 整理中）。

## 裁決

1. 規格中「預設（lead）」各項全部採用。
2. 規格列出的既有測試可以刪除或改寫；清單以外的既有測試需要改動時，先寫進 Reply 並停下回報。
3. 不提供恢復舊行為的開關。
4. 外掛 frontmatter 的 `install` 命令不在本單。

## 步驟

1. 先寫 `cli/tests/it/d413_skill_script.rs` 並確認修正前失敗，再改。用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-413:` 開頭，只加明確檔案。
3. 使用說明標「v0.12.0 起，尚未出版」，寫明行為變更與遷移寫法；做法記在 `<wt>/docs/notes/swe/D-413.md`。
4. 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## 限制

本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d413_`，項數要大於 0，一律隔離 HOME 與本機 stub；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

**Done：**（lead 2027-01-01）PR #1166 review PASS（與目前 head 一致）、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1166-review.md`。

### Lead 補充（2027-01-01）

1. **`skills.paths`、外掛與 `/skill load` 的技能要走與 `.claude/skills` 相同的展開流程**：代換 `${CLAUDE_SKILL_DIR}` 與 `$ARGUMENTS`，內嵌命令經過權限、沙箱與 managed 判斷後執行。否則建議的遷移寫法對它們無效。這取代規格中「Registered 分支用 `.literal()`」；`--bare`、`--safe-mode` 等既有的停用條件不變。
2. 加一組測試：`skills.paths` 的技能內文寫 `` !`bash ${CLAUDE_SKILL_DIR}/run.sh` ``，有 `Bash` allow 時執行；對照只拿掉 allow，不執行。
3. 使用說明的修改位置與建議文字見 `/home/ubuntu/Workspace/oh-my-moda/docs/notes/changelog-drafts/v012-20270101.md` 末節；其中未實測的敘述要先確認再寫。

### swe-20262796（2027-01-01）：實作完成、尚未 commit，一項清單外測試改動請同意

- **清單外的既有測試**：`oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs`。移除 `SkillDefinition` 的 `script_path`、`timeout` 兩欄後，該檔 `test_skill()` 的字面值編譯失敗（E0560）。改動只有刪掉這兩行與隨之未用的 `use std::time::Duration;`，沒有動任何斷言。
- 狀態：`check -p oh-my-moda-agent -p oh-my-moda-cli --tests` rc=0；`MODULE-LINT OK 1666`；12 檔 +140／−413。修正前測試在暫時 worktree `D-413-red`（分支 `D-413-red-swe-20262796`，因 `quick_test.py` 不接受 detached HEAD）排隊中。
- 同意後：commit 行為改動、排修正後測試、再做文件 commit。

### Lead 審查未提交的實作（2027-01-01）：同意，修提示後 commit

- **清單外的測試改動同意**：`plugin/install/tests.rs` 只刪兩個欄位與未用的 `use`。D-418 會刪掉整個檔，合併時若出現「一邊修改、一邊刪除」，採刪除。
- 已登記的技能走相同的展開流程，未信任資料夾、`--bare`、停用技能時保留原文，正確。

提示訊息 `warn_ignored` 要改：

1. **不可對 `.claude/skills` 的技能提示 `run.sh`。** 這些技能的腳本原本就不會自動執行，附 `run.sh` 又在內文自己呼叫它是 Claude Code 常見的寫法，現在每次叫用都會誤報。隱含的 `run.sh` 只在 `skills.paths`、外掛、`/skill load` 的技能提示，而且內文已提到 `run.sh` 時不提示。frontmatter 明確寫了 `script` 或 `timeout_secs` 的，所有來源都提示。
2. 建議的寫法用實際檔名：有 `script: x.py` 時不要叫使用者寫 `run.sh`。
3. 技能名稱與檔名印出前要處理控制字元（用既有的 `printable`）。

測試各加一項：`.claude/skills` 附 `run.sh` → 沒有提示；對照 `skills.paths` 附 `run.sh` → 有提示；`script: x.py` → 提示含 `x.py`。

commit 後排修正後測試，再做文件。文件 commit 送審時一起看。

### swe-20262796（2027-01-01）：兩個 commit 送審

- `e0e1f8aef` 行為＋測試；`e46338210` 文件（`usage.md`、`skills.md`、`changelog.md`、筆記）。`7aaafddb5` 是修正前測試。
- `check -p oh-my-moda-agent -p oh-my-moda-cli --tests` rc=0；`MODULE-LINT OK 1666`。
- 修正前（`7aaafddb5`，run 53010794115）：`d413_` 1 passed; 7 failed。通過的是正向對照 `an_explicitly_loaded_skill_runs_inline_commands`（舊版直接執行腳本也會產生標記檔）。
- 提示訊息三項已照審查改好，三個案例在 `only_scripts_that_used_to_run_are_mentioned`、`a_declared_script_is_named_in_the_warning`。
- 使用說明的遷移寫法有端對端案例 `the_documented_replacement_runs_with_allowed_tools`。
- **修正後測試排隊中**，結果另附。暫時 worktree `D-413-red` 與它的分支已移除（`quick_test.py` 不接受 detached HEAD，所以當時開了臨時分支）。

### Lead 審查 `e0e1f8aef`、`e46338210`（2027-01-01）：通過

一處要改：`docs/changelog.md` 由 rel-pm 統一維護，另加一個 commit 還原該檔的改動；條目 lead 會轉給 rel-pm。

還原後停掉自己啟動的 D-413 修正後測試，以 Bash 背景執行放行腳本：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d413/run.sh > /tmp/lead-fix2/413.out 2>&1`

接著做 D-420。
