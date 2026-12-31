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

### Lead 補充（2027-01-01）

1. **`skills.paths`、外掛與 `/skill load` 的技能要走與 `.claude/skills` 相同的展開流程**：代換 `${CLAUDE_SKILL_DIR}` 與 `$ARGUMENTS`，內嵌命令經過權限、沙箱與 managed 判斷後執行。否則建議的遷移寫法對它們無效。這取代規格中「Registered 分支用 `.literal()`」；`--bare`、`--safe-mode` 等既有的停用條件不變。
2. 加一組測試：`skills.paths` 的技能內文寫 `` !`bash ${CLAUDE_SKILL_DIR}/run.sh` ``，有 `Bash` allow 時執行；對照只拿掉 allow，不執行。
3. 使用說明的修改位置與建議文字見 `/home/ubuntu/Workspace/oh-my-moda/docs/notes/changelog-drafts/v012-20270101.md` 末節；其中未實測的敘述要先確認再寫。
