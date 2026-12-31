# 功能描述
允許危險地跳過權限檢查功能提供兩個選項（--allow-dangerously-skip-permissions 和 --dangerously-skip-permissions）來控制是否允許 bypassing 所有權限檢查，這些選項僅在沙盒環境中無網路訪問時建議使用。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--allow-dangerously-skip-permissions`: 使 bypassing all permission checks 成為一個選項，但預設未啟用。建議僅在無互聯網訪問的沙盒中使用。
- `--dangerously-skip-permissions`: 直接 bypass all permission checks。建議僅在無互聯網訪問的沙盒中使用。
【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個在受控沙盒環境中工作的開發者或自動化系統管理員，我想要能夠在特定受限且安全的環境中暫時禁用 Claude Code 的權限檢查機制，這樣我就可以在不需要逐個回應權限提示的情況下運行自動化腳本或執行受信任的操作。同時，我需要這些選項默認是安全的（不啟用或需要顯式啟用），以避免在不安全環境中意外啟用。

# 功能需求 (FR)
FR-019-01: 系統必須接受 `--allow-dangerously-skip-permissions` 選項來使 bypassing all permission checks 成為一個可選選項（預設未啟用）
FR-019-02: 系統必須接受 `--dangerously-skip-permissions` 選項來直接 bypass all permission checks
FR-019-03: 當 `--allow-dangerously-skip-permissions` 被啟用時，系統必須提供方式來顯式啟用 bypassing 權限檢查（具體機制待實作決定）
FR-019-04: 系統必須適當處理這些選項的組合使用（例如，同時指定兩個選項時的行為）
FR-019-05: 系統必須提供方式來查看當前危險權限跳過選項的狀態

# 非功能需求
NFR-019-01: 這些選項的處理不應該顯著增加啟動時間
NFR-019-02: 系統應該提供清晰的文檔說明這些選項的具體行為和安全含義
NFR-019-03: 系統應該適當處理在不安全環境中使用這些選項（應該提供明確的警告但繼續運行，因為最終責任在使用者）
NFR-019-04: 這些選項應該與權限模式機制（--permission-mode）正常互動

# 驗收條件（可測試）
AC-019-01: 執行 `claude --allow-dangerously-skip-permissions --print "test"` 時，系統應該允許使用者後續選擇 bypassing 權限檢查
AC-019-02: 執行 `claude --dangerously-skip-permissions --print "test"` 時，系統應該直接 bypass all permission checks
AC-019-03: 執行 `claude --allow-dangerously-skip-permissions --dangerously-skip-permissions --print "test"` 時，系統應該有明確的行為（建議：--dangerously-skip-permissions 優先）
AC-019-04: 系統應該提供指令來查看當前危險權限跳過選項的狀態
AC-019-05: 在普通環境中使用這些選項時，系統應該提供適當的警告但繼續運行

# root／sudo 限制（SA-019；sa 2027-01-01）

CC 2.1.358 實測（user namespace 內 uid 0，隔離 HOME、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-019/out/cc-2.1.358.txt`。

以 root 啟動時，下列任一者 → 結束碼 1、不送請求，stderr 一行 `--dangerously-skip-permissions cannot be used with root/sudo privileges for security reasons`（`-p` 與互動相同）：

- `--dangerously-skip-permissions`
- `--permission-mode bypassPermissions`
- `--allow-dangerously-skip-permissions`（單獨給也拒絕）
- 使用者 settings 的 `permissions.defaultMode: "bypassPermissions"`

不拒絕的情形：專案 settings 的 `defaultMode: "bypassPermissions"`（照常啟動、不生效）；設 `IS_SANDBOX=1` 或 `CLAUDE_CODE_BUBBLEWRAP=1`（照常啟動且略過權限）。

- FR-019-06：ommd 照上表；訊息照原文（旗標名相同）。非 root 行為不變。
- AC-019-ROOT-01：uid 0 下四種方式各一例 → 結束碼 1、訊息如上、假端點沒有請求。對照：非 root 同指令照常執行。
- AC-019-ROOT-02：uid 0 加 `IS_SANDBOX=1`（或 `CLAUDE_CODE_BUBBLEWRAP=1`）→ 略過權限執行；專案層 `defaultMode` → 啟動且非唯讀 `Bash` 不執行。
- FR-019-07（PM 2027-01-01，照 CC）：root 下即使 bypass 已停用（`disableBypassPermissionsMode: "disable"`），單獨給 `--allow-dangerously-skip-permissions` 仍結束碼 1（root 訊息）；`--dangerously-skip-permissions`、`--permission-mode bypassPermissions` 在停用時照常啟動、不生效。非 root 停用時三者皆照常啟動、不生效。
- FR-019-08（PM 2027-01-01，照 CC）：`--restricted` 併用 `--allow-dangerously-skip-permissions`、`--dangerously-skip-permissions` 或 `--permission-mode bypassPermissions` → 結束碼 1、不送請求，訊息 `Error: bypassPermissions not supported in restricted mode`。**不限 root**（uid 0 與 1000 相同）。單獨 `--restricted` 照常啟動。
- 輸出（FR-019-07、08）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-019/out/cc-disabled-restricted.txt`（CC 2.1.358，停用設定放使用者層）。
- 未測：`sudo` 由一般使用者啟動（依 uid 0 推定）、managed 層的 `defaultMode`。

# 相依
- 權限檢查系統（必須能夠根據這些選項啟用或禁用所有權限檢查）
- 選項解析系統（必須能夠正確解析和處理這兩個相關選項）
- 安全警告系統（必須能夠在適當時提供使用警告）
- 狀態報告系統（必須能夠報告當前選項的狀態）

# 建議里程碑
M1 - 這是一個進階的安全控制功能，但由於其風險性，建議在實作的最初階段就完成以確保基礎框架到位

# 開放問題
- 當 `--allow-dangerously-skip-permissions` 被啟用時，具體的機制來啟用 bypassing 權限檢查應該是什麼？（例如：是否需要額外的確認步驟？）
- 系統應該如何區分和處理這兩個選項的語義差異？
- 是否應該提供選項來指定 bypassing 權限檢查的範圍（如僅特定類型的權限）？
- 這些選項應該如何與具體的權限模式（如 manual、auto 等）互動？

## PM 裁決（2027-01-01，docs/architecture/SA-019/design.md 第 6 節第 3～8 點）

- `--dangerously-skip-permissions` 優先於明示的權限模式（照 CC）。
- bypass 停用時旗標視為沒有帶，回到明示的模式或設定檔的模式；REQ-173 FR-173-08「固定回 Manual」只用於要求值就是 bypass 的情形。
- 以 root 進入 bypass（主會話，互動與 `-p`，任何途徑）拒絕啟動；`IS_SANDBOX=1` 例外（照 CC 實測）。不相容改動，寫入 changelog。**採用 FR-019-06（c9a1a70ad）：** 例外另含 `CLAUDE_CODE_BUBBLEWRAP=1`；單獨給 `--allow-dangerously-skip-permissions` 也拒絕；專案層 `defaultMode` 不拒絕也不生效。
- 受限模式忽略 `--permission-prompts auto` 並警告，不以錯誤結束。
- `blockReads` 下 bypass 的讀檔命令是否詢問另立 SA-437；首次使用責任確認與 `--bg` 限制另立 SA-438。

> 2027-01-01（sa）：新增 root／sudo 限制（FR-019-06、AC-019-ROOT-01、02）。
