**Task ID:** SA-200
**PR:** #77 https://github.com/wusung/oh-my-moda/pull/77
**分支：** SA-200-swe-20261261
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**Head：** fa854c0b13566b87ed6466d8abeb27dca5e9202d
**標題：** Redo：確認 AC-200-01 已修正，QA 失敗為端點 400 環境問題
**開立：** task_pr.py 2026-12-12 17:15:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-200
**分支：** SA-200-swe-20261261
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**派工單：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261/handoff/SA-200-redo-swe.md
**Head：** fa854c0b
**git log main..HEAD：**
fa854c0b SA-200: Redo 確認 AC-200-01 已在 HEAD 修正；QA 失敗為端點 400 環境問題

**改動檔案與原因：**
無程式碼檔異動（空提交）。SA-200 互動模式工具呼叫渲染（REQ-200）的核心修正 tool_summary／first_command_line（FR-200-01 工具摘要單行截断）已於 4b7a95b2／68b1f933 修正並入 HEAD bf1c0ca2。d023_interactive_tool_rendering 整合測試靜態涵蓋 FR-200-01/02/04/05/06/07/09。

**未做項目與原因：**
- d018_input_echo 測試失敗（backspace 編輯行、預打輸入不重複回顯）：cargo 闸门阻断本地编译/测试，無法复现或修复，須待 CI / platform 判定。
- cargo build 失敗（CI #48417923162、#48423378147）：同上，無法在本地编译，須待 CI / platform 判定。
- cargo check --workspace：同上，本地無法執行。

**驗收條件：**
- AC-200-01：● Bash( 標頭恰好一行（tool_summary 已取第一非空行，修正已入 HEAD）。但三輪 QA 實測均因端點 127.0.0.1:4000 回 HTTP 400，未發生任何工具呼叫，未能在端點上黑箱驗證；PM 2026-12-12 12:40 判定為驗收環境問題，非實作缺陷。
- AC-200-02/03/04/05/07：需要端點正常運作才能觸發工具呼叫，目前不可觸達。
- AC-200-06：--print 輸出與落地前逐位元組一致（QA ✅）。
- AC-200-09：非 TTY 輸出不含 ●／⎿／spinner（QA ✅）。
- AC-200-08：cargo test --workspace 全綠，由 platform 負責編譯測試（本地 cargo gate 阻斷，無法本地驗證）。

**PM 判定（2026-12-12 12:40）：** 驗收環境問題——模型端點憑證未到位，非實作缺陷；不列 Redo、不派 swe。本 Redo 僅遵照 pump 規則 11 自動派單，建立 commit 與 task PR 供 CI / platform 最終判定。

**Lead 裁決（2026-12-12）：撤下 PR #77。** 理由：merge-guard FAIL 係因無程式碼改動（空提交），非實作缺陷。SA-200 驗收 FAIL（條件 #1 AC-200-01）係驗收環境問題（沙盒未帶 proxy 憑證，端點 127.0.0.1:4000 回 HTTP 400，未發生任何工具呼叫），非實作缺陷，不需修正程式碼，更不應再派 swe。本 Redo PR 不應合入 main，請由使用者在 GitHub 關閉 PR #77；SA-200 延到下一版，在具備 proxy 憑證的正確驗收環境中重新驗收（詳見 handoff/SA-200-redo-pm-lead.md Reply）。
