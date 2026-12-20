# CC 2.1.353 acceptEdits 對 cwd 外 Write／Edit 的處理（sa → PM）

日期：2026-12-20。來源：PM 派工（lead REQ-289 OQ-5 裁決 8b9d599ba 提到另案）。

## 結論
CC `-p --permission-mode acceptEdits` 下，cwd 外的 Write／Edit 不會自動放行，而是**需要核准**（ask）：
- 沒有 handler（`-p` 預設 host）時被拒；
- 帶 `--permission-prompts none` 時也被拒；
- 帶 `--permission-prompt-tool` 時會去詢問那個工具。

路徑在 `--add-dir` 或設定 `permissions.additionalDirectories` 內時，視同 cwd，**自動放行**。

ommd 現行 acceptEdits（`crates/oh-my-moda-config/src/permission.rs:401-402`）對 `ToolClass::FileEdit` 不限路徑一律放行，與 CC 不一致：cwd 外的路徑 CC 要求核准，ommd 直接放行。

## 環境
- 本機假 Messages API，隔離 `CLAUDE_CONFIG_DIR`，假金鑰。
- cwd = `/tmp/cc043/proj`；cwd 外的目錄 = `/tmp/ccae/t`，內有既有檔 `e.txt`（內容 `OLD`）。
- 模型依序呼叫：
  1. Write `/tmp/ccae/t/w.txt`（cwd 外新檔）
  2. Read `/tmp/ccae/t/e.txt`
  3. Edit `e.txt`（OLD→NEW）
  4. Write `/tmp/cc043/proj/w.txt`（cwd 內對照）
- 指令：`claude -p go --output-format stream-json --verbose --permission-mode acceptEdits <旗標>`。
- 證據：`/tmp/ccae/out/<情境>/stdout.json`，暫存、未進 repo。

## 結果

| 情境 | cwd 外 Write | cwd 外 Read | cwd 外 Edit | cwd 內 Write |
|---|---|---|---|---|
| acceptEdits（預設 host，無 handler） | 拒：`Claude requested permissions to write to /tmp/ccae/t/w.txt, but you haven't granted it yet.` | 拒：`… permissions to read from …` | 未到權限檢查（Read 被拒，所以是 `File has not been read yet`） | 放行 |
| acceptEdits ＋ allow `Read(//tmp/ccae/**)` | — | 放行 | **拒**：`Claude requested permissions to write to /tmp/ccae/t/e.txt, but you haven't granted it yet.` | — |
| acceptEdits ＋ `--permission-prompts none` | 拒：`… no approval surface … denied automatically` | 同左 | 未到權限檢查 | 放行 |
| acceptEdits ＋ `--permission-prompt-tool`（stub 一律 allow） | 放行 | 放行 | 放行 | 放行；stub 收到 **3 次** tools/call（Write、Read、Edit 都是 ask） |
| acceptEdits ＋ `--add-dir /tmp/ccae/t` | **放行** | 放行 | **放行**（e.txt 變 NEW） | 放行；stub 0 次 |
| acceptEdits ＋ 專案設定 `permissions.additionalDirectories: ["/tmp/ccae/t"]` | **放行** | 放行 | **放行** | 放行 |
| 對照：default ＋ `--add-dir /tmp/ccae/t` | 拒（haven't granted） | 放行 | 拒（haven't granted） | 拒 |

## 判讀
- CC acceptEdits 自動放行檔案編輯的範圍是「工作目錄」，也就是 cwd 加上 `--add-dir` 加上 `additionalDirectories`。範圍外的編輯會走提示流程，`-p` 沒有人回答就被拒。
- default 模式下，`--add-dir` 只讓該目錄可讀，寫入仍要核准。
- **附帶的另一個差異**：CC 在 default／acceptEdits 下，連 cwd 外的 **Read** 也要核准；ommd 的 `ToolClass::ReadOnly` 不限路徑一律放行（`permission.rs:396`、`402`）。是否一併登錄，請 PM 判斷。
