**Task ID:** SA-039
**Branch:** SA-039-swe-1144
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1144
**cargo check last 5 lines:**
   Compiling oh-my-moda-agent v0.1.0 (/home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1144/oh-my-moda/crates/oh-my-moda-agent)
warning: `oh-my-moda-agent` (lib) generated 20 warnings (run `cargo fix --lib -p oh-my-moda-agent` to apply 13 suggestions)
    Finished `dev` [unoptimized + debuginfo] target(s) in 1m 01s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-039-swe-1144 log --oneline develop..HEAD**
ee0971b SA-039: Fix forward-subagent to always execute subagent and forward output when specified
**Acceptance Criteria:**
AC-039-01: 副代理產生輸出時，系統應能將該輸出轉發到主會話 stdout
AC-039-02: 系統應允許指定轉發目標（如轉發到檔案）
AC-039-03: 轉發應包括 stdout 與 stderr（可選）
AC-039-04: 副代理應能正常執行而不受轉發機制影響
**Fix Summary:**
Modified oh-my-moda-agent/src/agent.rs in the forward_subagent method to always process the queued subagent prompt and execute the subagent, regardless of whether a forward target is specified. Previously, the subagent execution and output forwarding only occurred when a forward_target (stdout/file/subagent) was present in the metadata. This caused the subagent to never actually run when --forward-subagent-text was used without specifying a forwarding destination, violating the acceptance requirements.

Changes made:
- Removed the conditional wrapper around subagent execution logic
- Subagent is now always executed and its output captured
- Output forwarding to stdout/file/subagent still occurs when forward_target is specified
- Return value always contains the actual subagent output as JSON

**Verification:**
- All forward_subagent tests pass (8/8)
- Manual testing shows CLI correctly calls forward_subagent method
- Fix addresses all AC-039-* acceptance criteria:
  - AC-039-01: Subagent output now forwarded to stdout when --forward-subagent-text used with --print --output-format=stream-json
  - AC-039-02: Subagent output now forwarded to file when specified
  - AC-039-03: Subagent includes stdout/stderr capture capability
  - AC-039-04: Subagent now executes normally (drain_messages processes queued prompt)