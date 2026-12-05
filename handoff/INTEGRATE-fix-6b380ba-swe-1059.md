**Task ID:** INTEGRATE-fix-6b380ba
**From:** Lead（wD:pT）
**To:** swe-1059
**Assignee:** swe-1059

**Background:**
develop @ 6b380ba 整合失敗：`cargo test --workspace` 中 `name_validation.rs` 的 `name_128_chars_accepted` 失敗（見 `/home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-fail-6b380ba.md`）：

```
ommd: no API key configured for model endpoint host 127.0.0.1: ...
command=`OMD_SESSIONS_DIR=... ommd --name <128×b> --session-id 123e4567-...-0103 --print "x"` code=1
```

根因：SA-056（2df84ad）新增的 `crates/oh-my-moda-cli/tests/name_validation.rs` 在「128 字元名稱應被接受」路徑跑 `--print`，會真的呼叫模型；SA-056 開發機有憑證故本機綠，整合機無憑證 → exit 1。其餘 3 個測試（空/空白/129 字元）在進入模型前就以 exit 2 結束，故通過。這與 from_pr 同類問題（BOOT-1 讓 --print 真正呼叫模型），swe-1056 先前已修 from_pr.rs——**本任務專修 name_validation.rs**。

**Scope:**
1. 修 `crates/oh-my-moda-cli/tests/name_validation.rs`：讓 `name_128_chars_accepted`（及同檔任何會到達模型呼叫路徑的案例）改用共享本機 mock（比照 `crates/oh-my-moda-cli/tests/common/mod.rs` 的 `with_mock_env()` 與 `tests/boot1_model.rs`／BOOT-1 fix 後的 `tests/from_pr.rs` 手法：TcpListener mock + `ANTHROPIC_BASE_URL=http://127.0.0.1:<port>` + 假 token + `OMD_SESSIONS_DIR`/HOME 隔離）。被測行為（128 字元接受、驗證錯誤 exit 2）不得放寬。
2. 全庫覆核：`rg -n '"--print"|"--interactive"' crates/oh-my-moda-cli/tests/`，逐檔確認每個會到達模型呼叫的案例都走 mock；特別注意 SA-056（2df84ad）與 BOOT-1（32f77fa）引入的測試。逐項列在回覆（檔案＋判定＋理由），即使不需改也要列出。
3. 禁止依賴真實網路、真實 127.0.0.1:4000 代理或環境既有憑證讓測試變綠。

**Acceptance Criteria:**
1. 乾淨環境全綠：`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u MODA_API_KEY cargo test --workspace` → exit 0（貼真實輸出摘要）；另 `HOME=$(mktemp -d) cargo test -p oh-my-moda-cli --test name_validation` → 4 passed。
2. 一般環境 `cargo test --workspace` 仍全綠。
3. diff 僅含測試檔（及必要的 tests/common 擴充）。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）。
2. Read `crates/oh-my-moda-cli/tests/name_validation.rs`、`crates/oh-my-moda-cli/tests/common/mod.rs`、`crates/oh-my-moda-cli/tests/from_pr.rs`（已修版，作為範式）、`crates/oh-my-moda-cli/tests/boot1_model.rs`。
3. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b INTEGRATE-fix-6b380ba-swe-1059 /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-6b380ba-swe-1059 develop`；cd 進去。
4. 實作 Scope 1–2；跑 AC1/AC2。
5. commit（訊息含 `INTEGRATE-fix-6b380ba`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only INTEGRATE-fix-6b380ba-swe-1059` → 清理 worktree 與分支。
6. 回覆 wD:pT：附 git log -1、AC1/AC2 真實輸出、Scope 2 掃描清單。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交；develop 只收 ff 合入；禁止 revert/reset。新整合由推進器自動觸發。
