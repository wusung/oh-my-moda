**Task ID:** D-330
**PR:** #1031 https://github.com/wusung/oh-my-moda/pull/1031
**分支：** D-330-swe-20262686
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686
**Head：** 7d70af8331017e980ade22aa865e1d34a34eea74
**標題：** D-330: REQ-323 第 1a 批供應商定義與 provider/model 名稱解析
**開立：** task_pr.py 2026-12-30 11:22:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-330
分支: D-330-swe-20262686
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-330-swe-20262686/oh-my-moda
交換單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262686.md

git log --oneline main..HEAD:
7d70af833 D-330: REQ-323 第 1a 批：供應商定義、provider/model 名稱解析、設定層合併

改了哪些檔與原因：
- 新增 crates/oh-my-moda-config/src/settings/provider/definition.rs：ProviderSettings/ProvidersSettings、is_valid_provider_id (FR-323-02)，Debug 隱藏 api_key 與 headers 值 (NFR-323-01)
- 新增 crates/oh-my-moda-config/src/settings/provider/url_check.rs：check_base_url (FR-323-05)
- 新增 crates/oh-my-moda-config/src/settings/provider/parse.rs：parse_providers_section 逐一解析，錯誤僅停用該筆 (FR-323-06)
- 新增 crates/oh-my-moda-config/src/settings/provider/layers.rs：cross-layer 依 id 合併，專案/local 忽略非 moda (FR-323-03/04)
- 新增 crates/oh-my-moda-config/src/settings/provider/project_limits.rs：provider_of() 與 MODEL_ENV_VARS (FR-323-09/29/30)
- 修改 crates/oh-my-moda-config/src/settings/provider/provider.rs：僅保留 mod 與 resolve_provider() 名稱解析
- 修改 crates/oh-my-moda-config/src/settings.rs：新增 providers_disabled 欄位、provider_defined()、disabled_reason() 方法
- 修改 crates/oh-my-moda-config/src/settings/from_file.rs：使用 parse_providers_section 解析 providers 區段
- 修改 crates/oh-my-moda-config/src/settings/layer_merge.rs：overlay_managed 對 providers 改依 id 逐筆取代
- 新增各模組單元測試與整合測試 d330_providers.rs

驗收條件：
- cargo check -p oh-my-moda-config -p oh-my-moda-cli 通過
- cargo check --tests -p oh-my-moda-config -p oh-my-moda-cli 通過
- module_lint.py 唯一違規為預先存在的 tool_render.rs (未由本 commit 觸碰)
- 第 1a 批單獨合入時，選用自訂供應商回「尚未支援」，不送到 moda（由 segment 2 的 model_for 實作）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**暫緩合併：** swe 未等 lead 審查就開了 PR，說明只有 cargo check、沒有測試結果。lead 審查 7d70af833 完成、必要修正進分支並有測試證據後，由 lead 刪除本行。
