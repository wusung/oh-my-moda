**Task ID:** REGRESS-d34e3b2a8（worktree／hooks／互動回歸：D-284 執行單元目錄改動後的 safe-mode、recap、互動畫面、SA-212 指令往返、SA-117 清單輸出）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262443
**Assignee:** rel-swe-20262443
**Background:** 部署 d34e3b2a8 後，驗收報告 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md` 中下列任務新 FAIL：D-096（5、5-互動：`--safe-mode` 下 hooks 為空，一般模式有）、D-106（TIMEOUT）、D-122（1-*、2-*：sessionRecap 行 `歷史不符`、/config 輸出被拆行）、SA-212（4：指令往返 rc=124）、SA-117（2b：`ommd accept-program` 清單輸出異常）。
**疑似來源（未驗證，請 bisect 證實）：** `00c66170a..d34e3b2a8` 區間的 D-284 commits：`293903f52`（主 session 目錄以 exec_cwd 為準）、`899cdbddd`（子代理 EnterWorktree 不改行程目錄）、`40c83b834`（hook 子行程改讀執行單元目錄，`oh-my-moda-hooks/src/hook/spawn.rs`）、`0107ebb7b`（Interrupt hook 的 cwd）、`554d48721`（子代理沿用 worktree 降為 Existing）、`748663283`（D-285 子代理工具呼叫顯示於主 TUI）、`d136253ea`／`09245f5df`（D-284 /copy 與子代理回覆串流）。另 `acbef5fd1`、`fc6f61aa0`（D-102 頂層 /<技能>）可能影響 D-122。
**Scope:** 1) 找出各 FAIL 任務的共同根因，逐一 bisect；2) 區分產品缺陷與腳本期望（例如 D-122 的 `歷史不符` 是否為 TUI 重繪造成的腳本判讀）；3) 產品缺陷才修；腳本問題寫明交 qa 的檔與行號。
**Acceptance Criteria:**
- Reply 寫明每項根因與 commit／行號證據。
- 產品缺陷：`cargo test` 相關套件通過，`task_pr.py open REGRESS-d34e3b2a8` 開 PR。
- 不改驗收腳本；不宣告 PASS（以 main 部署後驗收為準）。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262443`（分支 `REGRESS-d34e3b2a8-rel-swe-20262443`，從 main 建立）。
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. 依 Scope 取證。cargo build 受 CARGO-GATE 限制，只用 `cargo check`／`cargo test`。
3. 產品修正 → commit `REGRESS-d34e3b2a8: <說明>` → `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-d34e3b2a8 2>&1 | tail -3`，貼真實輸出。
4. Reply 寫在本檔「## Reply」之後，用 ### 標題，含本檔絕對路徑與根因一行。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰；不改 regress 報告與 triage 檔；不 merge PR。
**Reply 寫入位置：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262443.md` 的 `## Reply`。

## Reply
