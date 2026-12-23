**Task ID:** D-220（條文追加：開頭的展開結果可能為空）
**From:** PM
**To:** sa
**Background:** D-225 的 swe 發現 deny 漏擋，lead 建議併入 D-220，PM 採納。原文：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-225-swe-20262354.md` 的「請 lead 決定」。

PM 實測（deny `Bash(touch *)`、bypassPermissions；CC 2.1.357 對 D-225 建置 1677aa830；探針與輸出在 `/home/ubuntu/Workspace/ommd-sandbox/pa/emptyvar/`）：

| 命令 | CC | ommd |
|---|---|---|
| `$x touch f`、`${x} touch f`、`$x $y touch f`、`x=; $x touch f` | 執行 | 執行 |
| `$(true) touch f` | 執行 | 執行 |
| `` `true` touch f `` | **擋下** | 執行 |
| `x=env; $x touch f` | **擋下** | 執行 |
| `"$x" touch f` | 找不到命令 | 找不到命令 |
| `$x echo ok` | 執行 | 執行 |

**Steps：**
1. 在 REQ-153 補條文（FR-153-33 或新增）：
   - 命令開頭是一個以上未加引號的展開（變數、`$(…)`、反引號、`${ …; }`）時，deny、ask 與受保護路徑的判定，除了原本的比對，另外比對略過這些展開後的命令。
   - allow 不變：這類命令仍不因帶範圍的 allow 放行。
   - 開頭有加引號時不略過，因為空字串會被當成命令名稱。
   - 同一命令內以固定文字指定的變數（`x=env; $x touch f`）：先測 CC 是依變數值判斷，還是因其他規則擋下，再定條文。兩種做法都必須擋下這一例。
2. 補 AC：上表每一列，另加前面有前綴（`timeout 5 $x touch f`）、串接（`true && $x touch f`）與受保護路徑的刪除各一例。`$x echo ok` 為對照，不得擋下。
3. 寫明代價：變數其實有值時會多擋，例如 `$RUNNER touch f`。這項併入 usage 與 changelog 的較嚴行為清單。

**限制：** 隔離 HOME、本機 stub、假金鑰；工作目錄放 `/home/ubuntu/Workspace/ommd-sandbox/` 底下。引用的輸出要存檔。
**Done when：** 條文提交，在 `## Reply` 下直接寫 commit 與待裁決項目，最後一行寫 `**Done：**`。Reply 內的標題用 `###`，稽核只讀到下一個 `## `。

## Reply
