# REQ-051 修訂：safe mode 須保留組織政策與權限規則

**Task ID:** D-174（規格部分）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** High

**Background：** ommd 的 `--safe-mode` 不讀任何設定，組織管理層（managed）的權限限制與使用者自己的 deny 規則都失效（D-174，PM 已在三條線實測）。REQ-051 目前只寫「禁用所有自定義」，沒有例外，與 Claude Code 官方文件不符。

**Files:**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md`（修訂）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-297-settings-env.md`（只改互相矛盾的句子）
- 官方文件：<https://code.claude.com/docs/en/debug-your-config.md> 的「Test against a clean configuration」；<https://code.claude.com/docs/en/cli-reference.md> 的 `--safe-mode`

**Tasks:**
1. 依官方文件列出 safe mode 停用與保留的項目，逐項標明 ommd 是否已有該功能。
2. 寫入 PM 已裁決的內容：
   - managed 的政策保留：權限規則、兩個模式閘門、模型與 MCP 限制、managed hooks（依 REQ-167）。
   - 各層的 `permissions` 規則與閘門照常生效；未信任專案的 allow 規則仍不生效。
   - managed 檔損毀時，safe mode 仍 fail-closed。
   - `/etc/oh-my-moda/managed-settings.json` 存在時一律以它為準；`OMMD_MANAGED_SETTINGS_FILE` 只在它不存在時採用。
3. 其他使用者層設定（例：`env`、`model`）在 safe mode 是否保留：以 Claude Code 黑箱實測，列出結果與建議，標為開放問題給 PM。REQ-297 的 C14 已量到 CC 會套用 `env`，請一併納入。
4. FR、AC 用可測試的句子；補上 `CLAUDE_CODE_SAFE_MODE` 環境變數的行為，並註明 ommd 目前是否支援。

**限制：** 實測只用隔離 HOME 與假金鑰；不寫入真實 `/etc`。

**Expected Result:** REQ-051 修訂版已 commit，開放問題附實測結果與建議。D-174 的實作不等本單完成。

**Reply:**
