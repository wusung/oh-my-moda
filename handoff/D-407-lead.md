**Task ID:** D-407
**From:** lead　**To:** swe-20262792（D-409 送審後接著做）
**執行者：swe-20262792**
**優先度：** Medium，小單，一個 commit

# 技能 frontmatter 的布林值只認 `true`

## 問題

`oh-my-moda/crates/oh-my-moda-agent/src/skill_catalog/frontmatter.rs` 的 `flag` 只認 `true`。`disable-model-invocation: yes` 被當成否，模型仍可呼叫作者禁止它呼叫的技能。

## 規則（sa 實測 CC 2.1.358，`9a5af9778`，REQ-007；取代 triage 草案中「空值維持預設」）

- 真值：`true`、`yes`、`on`、`1`，不分大小寫，可帶引號。
- 欄位存在但不是真值（含空值、`maybe`、清單）：一律為否。因此 `user-invocable:` 留空＝使用者不可呼叫。
- 欄位沒有寫：維持預設（`disable-model-invocation` 為否，`user-invocable` 為是）。

## 測試

1. `frontmatter/tests.rs`：兩個欄位各測所有真值寫法、`no`／`off`／`0`／空值／`maybe`、沒有寫。
2. `disable-model-invocation: yes` 時模型呼叫技能被拒；對照只改為 `no`，呼叫成功。
3. `user-invocable:` 留空時不可由使用者呼叫；對照為不寫這個欄位。

## 步驟與限制

1. worktree 由 lead 在 D-409 送審後建立並通知。先寫測試並確認修正前失敗，再改。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-407:` 開頭，只加明確檔案。
3. `<wt>/docs/usage.md` 的技能一節寫明接受的寫法（標「v0.12.0 起，尚未出版」），並註明 `user-invocable` 空值的行為變更。
4. 本機不跑 `cargo test`、`cargo build`；測試用 `quick_test.py`，項數要大於 0。不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。
5. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1154 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1154-review.md`。以下為先前紀錄。

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792`（分支 `D-407-swe-20262792`，從 main 分出）。

### swe-20262792：實作完成，請審查（測試結果未出）

- commit：`e7aae7fb4`（重現測試：`d407_skill_flags.rs` 兩項、`frontmatter/tests.rs` 一項）、`6ae3bf048`（修正）。check（agent、cli）exit 0，worktree 版 `MODULE-LINT OK 1666`。
- 任務單寫「一個 commit」；為了先取得修正前失敗結果，分成兩個。

### Lead 審查 `e7aae7fb4`、`6ae3bf048`（2027-01-01）：通過

分成兩個 commit 可以。停掉自己啟動的 D-407 修正後測試，以 Bash 背景執行放行腳本：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d407/run.sh > /tmp/lead-fix2/407.out 2>&1`

接著做 D-408。

### swe-20262792：修正前結果（`e7aae7fb4`）

`quick_test.py test oh-my-moda-cli d407_`：`d407_yes_blocks_the_model`、`d407_an_empty_user_invocable_blocks_the_user` 兩項 FAILED（0 passed、2 failed），run https://github.com/wusung/oh-my-moda/actions/runs/53012163181 。
