**Task ID:** SEC-ommd-env（defect，安全）
**From:** coordinator（2026-12-07 安全審查；使用者：「依你的建議處理」）
**To:** PM（登錄 backlog，Source=defect）→ lead 派 swe
**Background:** ommd-moda 以環境變數 OMMD_AUTH_TOKEN 把 litellm master key 交給 ommd；ommd 的 bash 工具（crates/oh-my-moda-agent/src/tool/bash.rs `Command::new("sh")`）與 hook 子程序（crates/oh-my-moda-hooks/src/hook.rs）都繼承完整環境，模型或任務程式碼執行 `env`／`printenv` 就會把 key 寫進 session 檔（~/.moda/sessions，目錄 775）並送到上游模型。對標 Claude Code：子程序不應看得到 API 憑證。
**Scope:** bash 工具與 hook 子程序啟動時移除 OMMD_AUTH_TOKEN、OMMD_API_KEY、ANTHROPIC_AUTH_TOKEN、ANTHROPIC_API_KEY（`env_remove`）；session 目錄建立時權限 700。
**Acceptance Criteria:** ① 單元測試：設好上述變數後經 bash 工具執行 `env`，輸出不含這些變數名 ② hook 子程序同上 ③ 新建 session 目錄權限 700 ④ cargo test --workspace 通過。
**Notes:** 不要載入任何 skill。litellm virtual key（設預算與限定模型）需要 litellm 接資料庫，現在的 proxy 沒有 DB（/v1/models 以非 master key 會回「No connected db」），暫不採用；如要做屬資源決策，上報使用者。

## Reply

**Done：** 已在 backlog 中登錄 SEC-ommd-env 缺陷（第 328 行），描述正確，排序為 Pending High lead。
