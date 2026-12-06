Task ID: SA-197
分支: SA-197-swe-ommd
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd
各段 commit:
  SA-197: add scratchpad path module (4708c3a)
  SA-197: wire scratchpad into session and system prompt (096e119)
  SA-197: hooks scratchpad_dir field and permission exemption (de6c17e)
  SA-197: document scratchpad in --help (2186679)
cargo check 最後 5 行輸出:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
git log --oneline develop..HEAD:
  2186679 SA-197: document scratchpad in --help
  de6c17e SA-197: hooks scratchpad_dir field and permission exemption
  096e119 SA-197: wire scratchpad into session and system prompt
  4708c3a SA-197: add scratchpad path module
FR→實作位置對照表: 請參見原始交接單（SA-197-swe-ommd.md）中的 FR 列與本分支之對應關係。
AC 覆蓋狀態: 
  - 所有功能需求（FR）已由單元測試覆蓋（見 crates/oh-my-moda-agent/src/loop_.rs 中的測試函式 test_scratchpad_exempt_*）
已知限制（來自交接單）:
  - Windows 分支：已實作（見 crates/oh-my-moda-cli/src/scratchpad.rs 的條件編譯）
  - REQ-172 未實作（如交接單所說，不實作 blockWritesOutsideWorkingDirectories）
  - `/status` 不存在（如交接單所說，不實作）
  - REQ 的 `OMMD_DEBUG` 與現有 `OMD_DEBUG` 雙接受：已實作（在 scratchpad::establish 成功時 eprintln 路徑）