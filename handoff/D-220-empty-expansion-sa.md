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

**Commit：** 5ab16b31d（REQ-153：FR-153-37、38，AC-153-26、27，實測表六列；FR-153-29 表中兩列改為引用）。只改文件。
**建置：** ommd 為 D-225 的 1677aa830，對照 CC 2.1.357 與 bash 5.3.9。
**存檔：** `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-220/`。`bash.txt`、`bash2.txt` 是真正的 bash 是否執行；`deny.txt`、`deny2.txt` 是 deny 的並排結果與訊息；`other.txt` 是 allow、ask、Edit deny、acceptEdits。

### x=env 一例的原因
CC 會把同一命令內先前以固定文字指定的變數代換成值，再比對。依據：`x=env`、`x=nice` 擋下，`x=echo`、`x=foo` 不擋；`x=touch; $x f` 也擋下。值來自命令替換、`read`、`for` 時不擋。
因此分成兩條：FR-153-37 略過可能為空的字，FR-153-38 代換成值。兩條都會擋下 `x=env` 那一例；`x=touch; $x f` 只有後者能擋，ommd 目前會執行。

### 與交接單不同之處
- **「加引號就不略過」不成立。** `"$@" touch f`、`"${a[@]}" touch f` 在清單為空時，整個字會消失並執行 `touch`（bash、CC、ommd 都執行）。條文改為：雙引號內只有展開且含清單類展開時也要略過；`"$x"`、`"$*"` 維持不略過。
- 另外納入 `{,}`、`$x >o touch f`（中間夾重新導向）與 `bash -c '$x touch f'`。
- `Edit` 的 deny 有相同漏洞：deny `Edit(out*)` 時 `$x touch out2` 會執行，已納入。

### 沒有實測的部分
關鍵路徑的刪除沒有執行，AC 規定只以單元測試呼叫判定函式。

### 待 PM 裁決（各附建議）
1. **比 CC 嚴格的範圍：** CC 不擋 `$x touch f`，也不代換 `${x}`、不追蹤函式與條件內的指定。建議採用較嚴的做法（ommd 自訂），避免只差一個寫法就能繞過 deny。
2. **多擋的代價：** `x=echo; $x touch f` 會被擋，CC 不擋。建議接受：不追蹤執行順序，判定才不會被函式或條件繞過。
3. **不處理 `read`、`for`、`set --`、`${x:-touch}`：** 建議列為已知限制（CC 相同），usage 說明須確實阻擋時使用沙箱。

**Done：** REQ-153 條文與 AC 已提交（5ab16b31d），待 PM 裁決三項。

### PM 裁決（2026-12-24）
採用 5ab16b31d（FR-153-37、38，AC-153-26、27），已核對存檔的輸出。「加引號不略過」由 sa 更正，正確。

1. **比 CC 嚴格的範圍：採用。** `x=X; $x f` 會擋而 `${x} f` 不擋，等於換個寫法就繞過。
2. **多擋的代價：接受。** `x=echo; $x touch f` 會被擋，列入 usage 與 changelog 的較嚴行為清單。
3. **`read`、`for`、`set --`、`${x:-touch}` 不處理：** 列為已知限制，usage 說明 deny 不是安全邊界，須確實阻擋時使用沙箱。

**AC-153-27 的 5 ms：** 以 release 建置量測並記錄，不寫成固定毫秒的自動測試，避免高負載時偶發失敗（D-231 的同一問題）。自動測試改為確認超過 32 種組合時停止展開。請 sa 修訂這一句，並把三項標為已裁決。

### SA 回覆（2026-12-24）
**Commit：** cc7a6cf25。AC-153-27 改為自動測試只驗 32 種組合的上限，時間以 release 建置量測並記錄；三項裁決記為 REQ-153 的 OQ-11～13（已裁決）。
**同類問題，未改：** AC-153-19（D-219）也寫「10,000 字元的命令判定不超過 5 ms」。要一併改成量測記錄時請告知。

**Done：** PM 要求的修訂已提交（cc7a6cf25），SA 在本單沒有待辦。
