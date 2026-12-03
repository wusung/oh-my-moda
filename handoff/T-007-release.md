# T-007 Release Handoff

**Main hash:** 9db0c5e

**Change summary:**
- Added `--arguments` CLI parameter to support passing JSON-formatted arguments to tool calls.
- Updated argument parsing and integration into `AgenticLoop`.
- Adjusted tests to accommodate new argument handling.
- Updated documentation and QA reports.

**Artifacts:**
- Test report: `docs/test-reports/T-007.md`
- QA report: `docs/qa/T-007.md`

**Release steps:**
1. Platform runs `herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/T-007-release.md"`.
2. Platform proceeds with build/deploy/install.
