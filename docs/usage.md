# 使用方式說明

## 基本使用

```bash
ommd --help
```

## 互動模式

在互動模式下，ommd 會顯示工具調用和結果，顯著改善了使用者體驗：

### 工具調用顯示
當 ommd 調用工具時，會顯示：
- 標頭格式：`● <工具名>(<參數摘要>)`，例如 `● Bash(ls -l)`
- 工具名稱長度限制：最多 64 個字元，超過時使用省略號
- 參數摘要經過清理以防止逃逸注入（移除 ANSI 轉義序列等）
- 在 `--permission-prompts auto` 模式下，不會顯示重複的「自動核准」權限通知

### 結果顯示
工具執行結果會以以下格式顯示：
- 縮排區塊前綴：`⎿`
- 標準輸出：預設顯示前 3 行，超過時顯示 `… +N lines`（N 為省略行數）
- 標準錯誤：在是錯誤結果時顯示前 5 行（包含第一行錯誤訊息）
- 每行長度限制：最多 500 個字元，超過時使用省略號
- 空輸出顯示：`⎿ (no output)`
- 執行期間顯示 spinner 與經過時間（例如 `⠋ 3s`），結果顯示後該行消失

### 系統提示詞與模型文字
- 在需要系統提示詞的場合，ommd 會正確顯示可用工具資訊（如「可用工具：Bash、Write、Read...」），避免顯示空的系統提示詞
- 模型在工具調用之間的說明文字會正常顯示，不會被工具渲染內容吞掉或重排
- 在互動模式中，當模型獲取失敗時，ommd 會保留當前模型而非回退到環境變數指定的模型

## 進階功能

### 遠端控制
ommd 支援遠端控制功能，可透過網路介面進行操作。

### 插件系統
ommd 支援插件擴充，可透過 `/plugin` 指令管理插件。

#### 可用的插件指令

- `ommd plugin install <PLUGIN> [--version VERSION] [--force]`
  - 安裝插件，可選擇指定版本或強制重新安裝
  
- `ommd plugin list [--verbose]`
  - 列出已安裝的插件，使用 `--verbose` 顯示詳細資訊
  
- `ommd plugin enable <PLUGIN>`
  - 啟用指定的插件
  
- `ommd plugin disable <PLUGIN>`
  - 禁用指定的插件

### 版本查詢

ommd 支援查詢版本資訊以確認所執行的版本：

- `ommd --version`：顯示目前執行的版本號
- 版本號來源優先順序：
  1. 若環境變數 `OMMD_VERSION` 已設定且非空，顯示其值
  2. 否則顯示 Cargo.toml 中指定的套件版本
- 此功能使得透過 `v*` tag 進行版本控管成為可能，部署腳本會自動設定 `OMMD_VERSION` 以對應最近的 `v*` tag

### 除錯模式

ommd 提供除錯模式以協助開發者查看內部狀態：

- \`--debug\` 或 \`-d\`：啟用除錯模式，將除錯訊息輸出至標準錯誤
- \`--debug-file <檔案>\`：將除錯訊息寫入指定檔案而非標準錯誤

使用範例：
\`\`\`bash
ommd --debug --help
ommd --debug-file /tmp/ommd.log ommd --help
\`\`\`

### teleport 模式

ommd 支援透過 `--teleport` 旗標進入 teleport 模式，以恢復或傳輸至特定會話。

- `ommd --teleport`：建立新會話並進入 teleport 模式
- `ommd --teleport <session_id>`：傳輸至指定的會話 ID（必須是有效的 UUID）
- 此功能需要會話持久化（如果設定了 `--no-session-persistence` 將會錯誤）
- 進入 teleport 模式後，ommd 會顯示會話資訊並退出（類似 `--from-pr` 旗標）

使用範例：
```bash
ommd --teleport
ommd --teleport <session_id>
```
## 疑難排解

### 權限提示
如果遇到預料外的權限提示，請檢查：
1. 該操作是否真的需要權限
2. 權限設定是否正確（在 `~/.claude/settings.json` 中）

### 效能問題
如果 ommd 執行緩慢：
1. 檢查是否有大量工具調用被記錄
2. 考慮調整日誌等級