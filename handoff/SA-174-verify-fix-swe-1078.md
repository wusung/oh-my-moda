**Task ID:** SA-174（verify-fail 修復回派）
**From:** Lead
**To:** swe-1078（wD:pD5，worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model，分支 SA-174-fallback-model）
**依據:** handoff/SA-174-verify-fail.md（platform，批次 BATCH-20261205-2040）；AGENTS.md §2（FAIL 退回原 dev-N 修）

## 背景

SA-174 在批次 BATCH-20261205-2040 合併 SA-175（45d671e，已先合入成功，merge commit e2b70d0 in batch worktree）後發生衝突，整支退回。SA-174 尚未入 develop。

## 步驟

1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model status --short --branch`，確認在 `SA-174-fallback-model` 且工作樹乾淨（僅可能有未追蹤的 target/ 等，勿 add）。
2. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model rebase SA-175-model-allowlist`（SA-175 分支 tip `45d671e`，語意上即 develop＋SA-175；勿 checkout 該分支）。衝突檔案：
   - `crates/oh-my-moda-cli/src/main.rs`（約 1092–1103 行：`--fallback-model` 旗標解析 vs SA-175 `--model` 政策閘）
   - `crates/oh-my-moda-config/src/settings.rs`（約 12 個區塊：Settings 欄位、`merge_and_validate`、`load_with_report`、`Default`；雙方都大幅擴充同批結構）
3. 解衝突原則（依 verify-fail）：
   - 保留雙方語意：SA-175 的政策層裁決（model_policy、managed/file 分層、resolve_default/filter_fallback_chain 等）＋ SA-174 的 fallback 解析（`--fallback-model`、`load_settings` fallback 解析、`generate_with_fallback` 等）。
   - `merge_and_validate` 的 warnings 聚合順序（SA-175 在前或 SA-174 在前皆可），但**不得遺漏**任一邊新增的 managed/file 分層裁決邏輯。
   - 不確定 SA-175 某段程式的意圖時，讀 `git show 45d671e -- <file>` 對照，**不要**改動 SA-175 分支本身。
4. 接 FR-175-10 過濾（本任務必做，verify-fail 已指出缺口）：
   - 位置：fallback 鏈解析處——`crates/oh-my-moda-agent/src/loop_.rs` 的 `generate_with_fallback`／`parse_fallback_model_flag`／`load_settings` 的 fallback 解析點（以 `rg "fallback"` 定位實際函式）。
   - 動作：鏈建立後呼叫 `filter_fallback_chain(&chain, &settings.model_policy)`（定義於 `crates/oh-my-moda-config/src/model_policy.rs`，先 Read 確認簽章）；`removed > 0` 時向 stderr 發一條單行警告（例：`warning: fallback 模型 <name> 被模型政策排除，已從備援鏈移除`）；回傳空 vec 時視同鏈未設。
   - 每個解析入口都要接（旗標、設定檔、env，依實際存在者為準），不可只接一處。
5. 驗證：`cargo check --workspace` 與 `cargo check --workspace --tests` 通過（僅既有 warning）。**不跑 `cargo test`／`cargo build`**（platform 批次執行）；不新增規格文件；不改 NFL-001.01。
6. `git -C ... add` 僅限本次修改的檔案（禁止 `-A`），commit 一則，訊息含 `SA-174`（例：`SA-174: rebase onto SA-175，解 main.rs／settings.rs 衝突，fallback 鏈接入 filter_fallback_chain`）。
7. 更新 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-174-merge-platform.md`：新 commit hash、rebase 說明、`git log --oneline SA-175-model-allowlist..HEAD`、cargo check 最後 5 行真實輸出、FR-175-10 接線位置清單、驗收條件逐條 ✅。
8. 完成後回報 Lead（wD:pT）一行。

**禁止**：不 merge、不 push、不 rebase 到其他分支、不修改 SA-175-model-allowlist 分支、不刪 worktree、不碰 develop／main、不 `git add -A`。
**注意**：rebase 會改寫原 `bf87d40`；這是預期行為（此分支尚未合入 develop）。
