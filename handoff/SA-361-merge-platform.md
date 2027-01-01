**Task ID:** SA-361
**PR:** #1216 https://github.com/wusung/oh-my-moda/pull/1216
**分支：** SA-361-swe-20262985
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
**Head：** 09cffb88df46aae125a004b87b7f0b179dd497b0
**標題：** SA-361 headersHelper 欄位、來源標記與執行器（Commit 1）
**開立：** task_pr.py 2027-01-01 22:07:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-361
分支: SA-361-swe-20262985
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985
派工單: /home/ubuntu/Workspace/oh-my-moda-wt/SA-361-swe-20262985/handoff/SA-361-lead.md
規格: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md 第 5 項
條文: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md

git log --oneline main..HEAD:
09cffb88df SA-361: 還原 handoff/，task PR 不得改動交接單；補寫 swe-20262994 筆記
9d95993781 SA-361: Commit 1 回覆寫入 handoff
1c2fbc360d SA-361 Commit 1: headersHelper 欄位、來源標記與執行器

本次修正與原因:
- merge-guard 擋下 PR #1216：task PR 不得改 handoff/，Commit 1（9d95993781）將回覆寫入 handoff/SA-361-lead.md（+54 行）。
- 以 `git checkout <merge-base> -- handoff/SA-361-lead.md` 還原交接單，與 main 的 handoff/ 保持一致；crates/ 程式碼本身無變更，Commit 1 的測試（headers_helper 12 單元測試、d087_ws）與 CI 先前皆通過，故僅退回 handoff/ 條件，不修程式碼。
- 同 commit 補寫 docs/notes/swe/SA-361.md 第 `## 2027-01-01 swe-20262994` 節（結果／根因／教訓）。

驗收條件 (Commit 1 範圍):
- McpServerEntry 接受 headers_helper 字串欄位（非字串/空字串由 serde 忽略，警告留待 Commit 2）
- McpServer.source() 正確回傳各來源：User/Local/Project/Flag/Agent/Plugin
- headersHelper 執行器：sh -c 執行、stdin 關閉、10 秒逾時 killpg 整個行程群組、stdout 上限 64 KB、stderr 捨棄
- merge_headers：同名標頭以 helper 為準（不分大小寫）；Host/Content-Length/Transfer-Encoding/Connection/Accept/Content-Type/mcp-session-id/mcp-protocol-version/mcp-method/mcp-name/mcp-param-* 不被覆寫
- 單元測試 12 通過；module_lint MODULE-LINT OK；cargo check 三 crate 通過；cargo test config 1351 通過
