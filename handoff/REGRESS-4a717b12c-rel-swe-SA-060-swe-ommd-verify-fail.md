**Task ID:** SA-060-swe-ommd-verify-fail（REGRESS-4a717b12c 回歸失敗，產品缺陷）
**From:** rel-triage（handoff/REGRESS-4a717b12c-triage.md）
**To:** rel-swe-SA-060-swe-ommd-verify-fail
**Background:** 部署 4a717b12c 後 SA-060-swe-ommd-verify-fail 回歸失敗。FAIL 4 `模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定`（兩次重試皆 rc=124，模型不發出 Grep tool_use）。疑似工具選擇/模型指派回歸，導致無法判定是否產生 regex parse error。
**分支／worktree：** 需自行從 main 建立 worktree，分支命名 `REGRESS-4a717b12c-rel-swe-SA-060-swe-ommd-verify-fail`。
**相關檔案：**
- `oh-my-moda/tests/acceptance/SA-060-swe-ommd-verify-fail.sh`：驗收腳本（要求模型以 pattern='Ultrareview {' 呼叫 Grep）
- `oh-my-moda/crates/oh-my-moda-agent/src/`：工具選擇與模型指派邏輯（Grep 工具註冊與可用性）
- `oh-my-moda/crates/oh-my-moda-cli/src/`：--tools 旗標與工具允許清單
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read handoff/REGRESS-4a717b12c-triage.md SA-060-swe-ommd-verify-fail 段落，確認失敗項目。
3. 從 main 建立 worktree，分支命名 `REGRESS-4a717b12c-rel-swe-SA-060-swe-ommd-verify-fail`。
4. 調查 Grep 工具註冊與模型工具選擇邏輯，修正使模型會以字面 pattern 'Ultrareview {' 呼叫 Grep，確保 cargo check 與 cargo test 通過。
5. `git commit -m "SA-060-swe-ommd-verify-fail: <修正說明>"`，`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-verify-fail` 開 PR。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。
