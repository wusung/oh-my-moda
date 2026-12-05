**Task ID:** SA-045
**From:** swe-61
**To:** platform
**Assignee:** platform (wD:pZ)

**Main hash:** d17438a（`git merge --ff-only SA-045-swe-61`，main 由 d58d033 → d17438a）

**變更摘要:**
- `omd` CLI 新增 `--plugin-url <url>`：從 HTTP(S) URL 下載 plugin .zip（30s 逾時、50 MiB 上限、僅 2xx），驗證後沿用 SA-044 的 plugin 載入路徑（zip-slip 防護、zip 解壓至暫存目錄、skill 註冊至 session registry、`/skill <name>` 可執行）。
- 無效 URL／非 http(s) scheme／連線失敗／非 2xx／非 zip 內容：stderr 明確錯誤 + exit 1。
- 新增整合測試 `oh-my-omda/crates/oh-my-omda-agent/tests/plugin_url_test.rs`（6 項，本機 loopback HTTP server，無外部網路依賴）。
- `docs/changelog.md` 已更新。

**報告路徑:**
- 測試：`docs/test-reports/SA-045.md`
- QA：`docs/qa/SA-045.md`

**請執行:** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-045`

**驗證重點（部署後可選）:** `omd --help` 應顯示 `--plugin-url <URL>`；`cargo test --workspace` 全綠（0 failed）。
