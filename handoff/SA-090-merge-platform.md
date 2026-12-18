**Task ID:** SA-090
**PR:** #347 https://github.com/wusung/oh-my-moda/pull/347
**分支：** SA-090-swe-20261758
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758
**Head：** ec2ad7d8a7012ae996499d2ab08817e0e57f3d90
**標題：** setup-token 實作已併入 main，本 branch 僅補交付筆記（無程式碼變更）
**開立：** task_pr.py 2026-12-19 01:28:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-090 Redo：setup-token 子命令客戶端程式碼已於 PR #220（bdf2bf0e）／#246（b9a97635dafd）併入 main；cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 皆通過（本次實測 exit 0，無失敗）。QA 先前失敗係因測試執行檔為舊二進位 ommd 0.6.0 @ 78bf1e5c，未包含此程式碼，非本 branch 程式缺陷。本 branch 僅補交付筆記，無 crates/ 程式碼變更；handoff/ 未作變更。

- Task ID：SA-090
- 分支：SA-090-swe-20261758
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758
- 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261761.md
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261758 log --oneline main..HEAD`：
  ec2ad7d8a SA-090: Redo swe-20261761；setup-token 實作已併入 main，本 branch 僅補交付筆記（無 crates/ 變更）
  7838f4e1f SA-090: Redo 驗收退回；setup-token 客戶端行為已依 REQ-079 實作，cargo check/test 全通過（AC-079-03／04 需後端配合）
- 改動與原因：
  - docs/notes/swe/SA-090.md：補 `## 2026-12-19 swe-20261761` 筆記（結果／根因／教訓，引用 SA-090-verify-fail.md 原文）。
  - 無 crates/ 變更：setup-token 實作已於 PR #220／#246 併入 main，本 branch 無程式碼缺口可補。
- 驗收條件（逐條對應退回原因 docs/acceptance/SA-090.md AC-079-01～04）：
  - AC-079-01：無訂閱時 `setup-token` 回 "Error: setup-token requires a Claude subscription. No token was created."、exit 1，不建立任何 token 檔（客戶端可通過）。
  - AC-079-02：訂閱中時產生 32-byte 安全亂數 token，寫入 `~/.ommd/token.json`（與 `auth login` 分離），權限 0600，並印至 stdout（客戶端可通過）。
  - AC-079-03：`build_model` 於未設定其他 API Key 時以 `load_setup_token()` 作為 api_key 後援，供 `--print` 等非互動呼叫使用；長效 token 是否被伺服器接受為有效認證，為後端簽發／驗證（後端相依，客戶端不偽造伺服器回應）。
  - AC-079-04：`auth logout`（不帶 `--provider`）併刪除 setup-token 檔（FR-079-05）；撤銷後伺服器對該 token 回 401/未授權，為後端撤銷（後端相依）。
- 結論：程式碼側已就緒且在 main；建議 QA 依 ACCEPT-procedure-qa.md 對 main 建置之執行檔重驗（舊 bin 已過期）。

**純文件：** 是**

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #347 8eb697af7812cb299470ab5aaa43c1570bbfe02b（pr_merge.py）
