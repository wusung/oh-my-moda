**Task ID:** SA-417
**PR:** #1243 https://github.com/wusung/oh-my-moda/pull/1243
**分支：** SA-417-swe-20263103
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103
**Head：** 579d3a5bc7cc868e5f42a2f1890efc595bda3a97
**標題：** SA-417: 修正 MCP schema list_changed 動態新增工具呼叫與 lint 超標
**開立：** task_pr.py 2027-01-02 18:37:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-417
Branch: SA-417-swe-20263103
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-417-swe-20263103/oh-my-moda

本次修正與原因：
- sa417 整合測試 fr15_list_changed_adds_good_keeps_bad_out 未給 stub 設定 STUB_CHANGE=extra，
  伺服器因此不發 notifications/tools/list_changed，好工具 extra 永遠不會進入目錄，導致第二請求
  無 mcp__t__extra。補上 STUB_CHANGE=extra，使 refresh 後好工具進清單、壞工具 bad 仍排除（FR-287-15）。
- tool_call.rs 將未登記工具的 MCP 後援抽成 mcp_fallback helper，使 process_tool_call 縮至
  100 行以內，通過 module_lint。
- flatten.rs merge_branches 壓縮至 100 行以內，通過 module_lint。

git log --oneline main..HEAD：
579d3a5bc7 SA-417: 修正 MCP schema list_changed 動態新增工具呼叫與 lint 超標
24149ce076 SA-417: 修正 MCP schema 測試字串與 flatten 匹配分支編譯錯誤
10de38e0fc SA-417: 修正 MCP schema 模組編譯失敗（flatten 借用衝突與 pub 可見度）
5d9fc2f442 SA-417: 不合規的 MCP schema 不讓請求失敗（第 3 批：整合測試、stub、文件）
ab540069d5 SA-417: MCP 被排除工具的模型告知段（第 2 批）
d9d1015aa6 SA-417: MCP input schema 攤平、排除與接線（第 1 批）

驗收條件：
- cargo test -p oh-my-moda-cli --test it sa417_mcp_schema：14/14 通過
- cargo test -p oh-my-moda-agent --lib schema：26/26 通過
- scripts/py/module_lint.py：MODULE-LINT OK
- cargo check --workspace：Finished，無錯誤

範圍：只修本任務問題；不合併 PR、不移除 worktree、不直接執行 gh、不 prompt platform、不送 coordinator。
