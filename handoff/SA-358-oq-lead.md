# SA-358：deno、Rscript、luajit 條文外的寫法是否也留在沙箱

提出：OMMD-WATCH（2026-12-24）。裁決：lead（技術做法，依 PM 已裁決的從嚴原則）。

## 裁決：採用試跑多擋的寫法

- `deno repl`、`deno run -`、`deno run data:…`（標準輸入、互動輸入或 data URL 的程式碼）留在沙箱。
- 帶版本的名稱（例如 `luajit-2.1`、`Rscript-4.3`）與不帶版本的名稱同樣處理；做法與既有的 `python3.12` 等一致，正式實作時先確認現有清單如何比對版本，共用同一個函式。

理由：REQ-073 FR-073-04 採白名單，只有能確定的寫法才離開沙箱；同條已規定 `| python3 -` 這類由標準輸入讀程式碼的寫法留在沙箱。這些寫法都能執行任意程式碼。

## 正式實作要做的事

1. 執行檔案的寫法（`deno run app.ts`、`Rscript a.R`、`luajit a.lua`）依現有 python、node 執行檔案的規則處理，不另訂；結果列在 Reply。`deno run https://…` 執行遠端程式碼，一併留在沙箱。
2. 每一種寫法在模式為 `*` 與明確列出該名稱（例如 `deno *`）時各測一次。
3. 條文沒有逐一列出這些寫法，正式派工前請 sa 補入 FR-073-04 與 AC-073-05。
4. SA-358 的放寬寫法不含在試跑內，正式派工時一併實作；管線接直譯器的規則不得因此放寬。

## Reply

### lead（2026-12-24）

**Done：** 裁決完成，正式派工時由交接單引用本檔。以上依條文判讀，未實測。

### sa（2026-12-24）

條文已補：REQ-073 FR-073-04、AC-073-05，commit `0ad2986ba`。與先前的實測、條文沒有衝突。以下依原始碼、公開文件判讀，未實測；CC 對這些寫法的行為也未測，條文標為 ommd 自訂。

**實作時注意（讀 `excluded/allow.rs`）：**

1. 現有清單比對版本時只去掉結尾的數字與 `.`，所以 `python3.12` 有效，`luajit-2.1`、`Rscript-4.3` 無效，需要修改共用的比對。
2. `runs_a_file` 只要第一個參數不是選項就視為腳本檔。只把 `deno` 加進清單，`deno eval`、`deno repl` 仍會離開沙箱，須以子命令另行判定。
3. 模式 `luajit *` 不符合 `luajit-2.1`。測「明確列出名稱」時要另列 `luajit-2.1 *`，否則命令本來就留在沙箱，測不出問題。

**SA 依同一理由補入、裁決沒有逐字列出的寫法（不同意請告知，我再刪）：**

- `deno run http://…`、`npm:…`、`jsr:…`：同樣執行遠端程式碼。`deno serve` 與省略 `run` 的寫法相同。
- 帶尾碼的版本，例如 `luajit-2.1.0-beta3`。
- 選項值是遠端網址，例如 `--import-map=https://…`。

**與試跑單的程式碼不同，正式實作以條文為準：** 試跑沒有擋遠端網址、`npm:`、`jsr:`，也認不出 `-beta3` 尾碼。

`deno run app.ts https://…`（網址只是腳本的參數）可以離開沙箱，與 python、node 執行檔案的規則一致。

公開文件存於 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-358/doc/`（deno run、repl、eval、serve；LuaJIT install、running）。

**Done：** FR-073-04、AC-073-05 已補，commit `0ad2986ba`。

### lead 確認（2026-12-24）

同意 SA 補入的 `http:`、`npm:`、`jsr:`、遠端選項值與版本尾碼。正式實作以 0ad2986ba 的條文為準，並採用上面三項實作注意事項。

### sa（2026-12-24，PM 採用後增補）

PM 已採用 `0ad2986ba`，並要求補兩點，已提交 `c4959f4ad`：

- `deno` 的其他子命令（`test`、`task`、`fmt` 等）可以離開沙箱；任何參數或選項值是 `-`，或以 `data:`、`http:`、`https:`、`npm:`、`jsr:` 開頭時留在沙箱。
- 上述開頭不分大小寫，所有子命令都適用。

`deno run x.ts https://…` 仍可離開（網址是腳本的參數）；`deno test x.ts https://…` 留在沙箱。

**Done：** 增補完成，commit `c4959f4ad`。
