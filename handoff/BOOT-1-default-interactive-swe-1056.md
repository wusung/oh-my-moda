**Task ID:** BOOT-1（PARITY Scope 1 補充：預設互動）
**From:** Lead（wD:pT）
**To:** swe-1056
**Assignee:** swe-1056（承 BOOT-1b 同一 context）

**Background:**
使用者 2026-12-05：「要對標 claude code」。目前部署版 ommd 無參數會印 `Hello, moda!` 後退出、`--print` 語意為「原樣印出」，皆與 Claude Code 不符。PM 已將此補充登錄進 BOOT-1（backlog 註記「對標 Claude Code 預設互動，見 handoff/PARITY-pm.md Scope 1」）。本單即該補充，從 develop（含 00f3d48 BOOT-1b）開分支。

**Scope:**
1. `ommd`（無參數，stdin 為 TTY）→ 進入互動模式（不再印 `Hello, moda!`）。
2. `ommd "<問題>"` → 進入互動模式，`<問題>` 作為第一句自動送出，模型回答後留在互動迴圈。
3. `ommd -p/--print "<問題>"` → 維持 BOOT-1 行為：送模型、印回答、exit 0。
4. Usage 顯示 `ommd`（不是 `oh-my-moda-cli`）。
5. `--interactive` 保留為 deprecated alias（行為＝預設互動入口），`--help` 標示 deprecated；不得刪除。
6. 無參數且 stdin 非 TTY → stderr 明確錯誤、exit 2（避免腳本掛住）；stdin 為 TTY → 互動模式。
7. 互動模式 EOF（Ctrl+D）行為維持現狀；`/exit` 正常結束。
8. 不動 BOOT-1b（--model/--list-models//model、fallback 鏈）與 SA-056 行為；不動 README（PM 管）。

**Acceptance Criteria:**
1. pty 下 `ommd` 進入互動介面；`ommd "請只回答數字：1+1=?"` 的輸出含 `2`（用 script/pty 實測，附真實輸出；模型回答內容不逐字斷言，只驗含 `2`）。
2. `ommd </dev/null; echo $?` → exit 2，stderr 含明確訊息。
3. `ommd --print "請只回答數字：1+1=?"` → 輸出含 `2`，exit 0（BOOT-1 行為不回歸）。
4. `ommd --help` 的 Usage 行含 `ommd`。
5. 既有依賴舊行為的測試（若有斷言「無參數印 Hello, moda!」者）更新為新預期；`cargo test --workspace` 全綠（貼真實輸出）；新測試涵蓋 1/2/3/4（互動部分可用 mock＋pty/stdin 模擬）。
6. 真實端點 smoke（http://127.0.0.1:4000）：`ommd "請只回答數字：1+1=?"` 輸出含 `2`（pty 送出 EOF 結束會話）。僅模型名出現在輸出，不得含 token。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）；Read 本單與 `handoff/PARITY-pm.md`。
2. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b BOOT-1-default-interactive-swe-1056 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-default-interactive-swe-1056 develop`；cd 進去。
3. 實作 Scope 1–7；測試（AC 1–5）。
4. 報告 `docs/test-reports/BOOT-1-default-interactive.md` 與 `docs/qa/BOOT-1-default-interactive.md`（真實輸出，含 pty smoke）。
5. commit（訊息含 `BOOT-1`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only BOOT-1-default-interactive-swe-1056` → 清理 worktree/分支。
6. 回覆 wD:pT：附 git log -1、測試摘要、AC 逐項。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交；develop 只收 ff 合入；禁止 revert/reset。
