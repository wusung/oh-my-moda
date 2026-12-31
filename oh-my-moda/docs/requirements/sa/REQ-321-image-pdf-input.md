# REQ-321：圖片與 PDF 輸入（貼上、`@` 引用、Read 工具）

**狀態：** 待 PM 裁決（2026-12-23）。**來源：** 官方文件巡檢（cc-changelog UPTODATE v2.1.357，總表未列功能）；https://code.claude.com/docs/en/tools-reference 、interactive-mode、permissions、keybindings、costs（2026-12-23 讀取）。本輪依官方文件，標 〔文〕；未實測項註明。
**相關：** REQ-301（`@路徑` 引用檔案，明列圖片與 PDF「另行評估」）、REQ-294（Read 上限）、REQ-298／REQ-172（檔案路徑權限與工作目錄限制）、REQ-285（互動輸入）、REQ-078（keybindings）、REQ-156（prompt 快取）、REQ-049（重送歷史訊息）。

# 功能描述
讓模型看得到圖片與 PDF：Read 工具讀圖片（PNG／JPEG／GIF／WebP）與 PDF 時，以視覺內容而非位元組送出；互動模式可從剪貼簿貼上圖片、或把圖片檔路徑貼上／拖入提示；訊息中的 `@圖片` 與 `@檔.pdf` 以圖片內容附加。

# 使用者故事
- 作為使用者，我想貼上一張錯誤畫面的截圖，讓模型直接看到。
- 作為使用者，我想 `@design.pdf` 或 `Read` 一張圖，讓模型讀取其中內容。

# 現況（ommd，讀碼 2026-12-23）
- `crates/oh-my-moda-agent/src/`、`crates/oh-my-moda-model/src/` 內沒有任何 `image`／`base64`／`media_type`／PDF 處理（`rg` 零命中）。Read 工具只回文字；訊息只送文字內容區塊。
- REQ-301 的 `@路徑` 明列「圖片與 PDF 引用」為「另行評估」，未涵蓋。
- 互動模式沒有貼上圖片、沒有 `[Image #N]`。

# Claude Code 行為（2.1.357，官方文件〔文〕）

## Read 工具
| 項目 | 行為 |
|---|---|
| 圖片 | PNG、JPEG、GIF、WebP 以**視覺內容**送出（非原始位元組）；送出前縮放／重壓到模型的圖片大小上限。 |
| 大圖 | 細節看不清時建議先裁切（如以 Bash 的 ImageMagick）再讀。 |
| 圖片過大 | 大於 **128 MB** 拒絕，錯誤要求縮小或匯出較小副本再讀。 |
| PDF | 短 PDF 整份讀；超過 **10 頁**以 `pages` 參數分段（如 `"1-5"`），一次最多 **20 頁**；分頁以 `pdftoppm` 繪製頁面。 |
| Jupyter `.ipynb` | 回所有 cell 與輸出（含視覺化）。本 REQ 不含，另評估（見「不在範圍」）。 |

## 互動模式貼上與引用
| 項目 | 行為 |
|---|---|
| 剪貼簿貼上圖片 | `chat:imagePaste`（`Ctrl+V`；Windows／WSL 為 `Alt+V`，WSL 兩者皆綁）。在游標處插入 `[Image #N]` chip，可在提示中依位置引用。 |
| 貼上／拖入圖片**路徑** | ommd 讀取該圖片；`Read(path)` 的 deny 規則也適用於貼上的圖片路徑與目錄列舉（v2.1.290+）。 |
| `@圖片`／`@檔.pdf` | 與 `@檔案`（REQ-301）相同流程，但以圖片／PDF 內容附加。 |
| 重送歷史 | 取回含貼上內容或圖片的提示再送時，完整內容與圖片一併重送（REQ-049）；清除的草稿保留最近十筆含圖片。 |

## 權限
- 貼上或拖入的圖片路徑，依 `Read(path)` deny 規則與工作目錄限制（REQ-172、REQ-298）判定；拒絕時不附、不透露檔案是否存在。

# 功能需求

## 第一批：Read 工具讀圖片與 PDF
- **FR-321-01 圖片格式與送出：** Read 讀 PNG、JPEG、GIF、WebP 時，以圖片內容區塊送給模型（base64＋media type），不回原始位元組。送出前縮放／重壓到模型圖片上限。無法解析為上述格式的檔案照現行當文字或二進位處理。
- **FR-321-02 大小上限：** 圖片超過 128 MiB（128×2²⁰ bytes）時拒絕，錯誤訊息要求縮小或匯出較小副本再讀（比照 CC）。重壓後仍超過模型上限時，回明確錯誤，不送出半截內容。
- **FR-321-03 PDF：** 短 PDF 整份讀；超過 10 頁時以 `pages` 參數分段，一次最多 20 頁，格式如 `"1-5"`、`"3"`、`"10-20"`；分頁以 `pdftoppm` 繪製。`pdftoppm` 不存在時回可行動的錯誤（指出需安裝），不中止會話。
- **FR-321-04 權限與範圍：** 圖片與 PDF 路徑一律先過 `Read` 的 deny／ask 規則與工作目錄限制（REQ-172、REQ-298、REQ-294 的上限對文字部分照舊）；拒絕時不讀、不透露存在與否。作業系統沙箱（REQ-073）只限制命令子行程，不套用於在 ommd 行程內執行的 `Read`（CC 實測：`sandbox.filesystem.denyRead` 的圖片仍讀得到）；要擋讀取須用 `Read` 的 deny 規則。

## 第二批：互動貼上與 `@` 引用
- **FR-321-05 剪貼簿貼上圖片：** 互動模式提供 `chat:imagePaste`（預設鍵同 CC：`Ctrl+V`，Windows／WSL `Alt+V`），在游標處插入 `[Image #N]` chip，送出時把該圖片以圖片內容附加，位置對應 chip。鍵位併入 REQ-078。
- **FR-321-06 貼上／拖入圖片路徑：** 在提示貼上或拖入圖片檔路徑時，ommd 讀取並以圖片附加，判定同 FR-321-04（含 deny 規則適用於貼上路徑與目錄列舉）。
- **FR-321-07 `@圖片`／`@檔.pdf`：** 訊息中的 `@` 引用圖片或 PDF 時，以圖片／PDF 內容附加（沿用 REQ-301 的流程、選單、不附情況與提示；取代 REQ-301 將圖片與 PDF 列為「另行評估」的部分）。
- **FR-321-08 重送與快取：** 取回含圖片的歷史提示再送時，圖片一併重送（REQ-049）；圖片內容的位置穩定，不破壞 prompt 快取（REQ-156）。

## 共用
- **FR-321-09 模型端點能力：** 僅在模型端點接受圖片內容區塊時提供本功能；端點不接受時，Read 圖片／PDF、貼上與 `@` 引用一律回可行動的說明（例如「目前的模型端點不接受圖片」），不送出半截請求，也不把圖片當文字塞入。判定方式與預設見 OQ-1。

# 非功能需求
- NFR-321-01：沒有圖片／PDF 時，Read 與訊息送出的行為、大小與 token 計算與現行相同。
- NFR-321-02：圖片以 base64 傳送，且不寫入 debug log（只記尺寸與 media type）。`PostToolUse` hook 的 `tool_response` 與 stream-json 輸出含完整 base64（照 CC，使用者自設的接收端）。
- NFR-321-03：縮放／重壓與 PDF 繪製有時間與記憶體上限，逾時回錯誤、不阻塞會話。

# 驗收標準
以本機 stub（宣告接受圖片內容）、隔離 HOME、假金鑰；圖片與 PDF 用測試產生的小檔，不含真人、不取自網路。

- AC-321-01（FR-01、02）：Read 一張小 PNG／JPEG／GIF／WebP → 請求含該圖片的圖片內容區塊（base64＋media type），非文字。128 MiB＋1 byte 的檔 → 拒絕、訊息要求縮小；stub 收到 0 個圖片區塊。
- AC-321-02（FR-03）：3 頁 PDF → 整份讀；15 頁 PDF 不帶 `pages` → 依分段規則讀前段並提示用 `pages`；`pages="1-5"` → 只該範圍；`pages="1-25"` → 拒絕或截到 20 頁（依實作，訊息說明上限）。`pdftoppm` 不存在（以 PATH 隔離模擬）→ 可行動錯誤，會話續行。
- AC-321-03（FR-04）：deny `Read(secret.png)` → Read 該圖被擋、不透露存在；工作目錄外的圖片路徑 → 依 REQ-172 擋下；只差 `sandbox.filesystem.denyRead` 的對照：`Read` 結果不變（仍讀得到）。
- AC-321-04（FR-05、06，第二批；互動 pty）：貼上剪貼簿圖片 → 出現 `[Image #N]`，送出後請求含對應圖片區塊。貼上圖片檔路徑、拖入圖片 → 同樣附加；deny 路徑 → 不附、顯示原因。
- AC-321-05（FR-07）：`@a.png`、`@doc.pdf` → 以圖片／PDF 內容附加；不存在、無權限 → 不附、互動顯示一行、`-p` 只寫 debug log（同 REQ-301）。
- AC-321-06（FR-08）：取回含圖片的歷史提示再送 → 圖片一併重送；同一會話重複送出時圖片區塊位置一致（快取前綴不變）。
- AC-321-07（FR-09）：stub 宣告**不接受**圖片 → Read 圖片／`@圖片`／貼上 → 都回可行動說明、stub 收到 0 個圖片區塊、會話續行、結束碼 0（`-p`）。

# 與 Claude Code 的差異（待 PM 裁決）

| OQ | 項目 | 說明與建議 |
|---|---|---|
| OQ-1 | moda 端點是否接受圖片、如何判定 | CC 走 Anthropic／相容端點，預設接受圖片。ommd 走 moda 端點，能力未知（未實測，須查證 moda→LiteLLM→NIM 是否支援圖片內容區塊）。**建議：** 以端點能力判定（啟動時或首次用到時探測／讀設定），不支援時依 FR-321-09 明確拒絕；預設採「偵測到才啟用」。此為 moda 平台需要，記理由。請 PM 裁決判定方式與預設。 |
| OQ-2 | 分批與優先 | **建議：** 第一批（Read 圖片與 PDF，FR-321-01～04、09）先行，價值最高且不依賴互動層；第二批（貼上與 `@`，FR-321-05～08）依賴 REQ-285／REQ-301／REQ-078。 |
| OQ-3 | Jupyter `.ipynb` | CC 的 Read 另支援 `.ipynb`（cell＋輸出）。**建議：** 不在本 REQ，另立（與圖片無關、牽涉 notebook 解析）。 |

# 不在範圍
Jupyter `.ipynb`（OQ-3）、`SendUserFile`（claude.ai 桌面應用）、MCP 工具回傳的圖片（mcp.md「Images in tool results」，另評估）、產生圖片或對外送出圖片。

# 分批建議
| 批 | 內容 | 前置 |
|---|---|---|
| 1 | Read 圖片與 PDF：FR-321-01～04、09 | 無（需端點能力，OQ-1） |
| 2 | 互動貼上與 `@` 引用：FR-321-05～08 | 批次 1；REQ-285、REQ-301、REQ-078 |

# 變更紀錄
- 2026-12-23：初版。來源：官方文件巡檢（總表未列，cc-changelog UPTODATE v2.1.357），補 REQ-301 明列「另行評估」的圖片與 PDF 輸入。依官方文件〔文〕，moda 端點圖片能力待查證（OQ-1）。

# CC 2.1.358 實測（SA-363；sa 2027-01-01，`docs/architecture/SA-363/`）

`-p`、bwrap 斷網、loopback stub。

| 項目 | 結果 |
|---|---|
| 上限 | 128×2²⁰＋1 bytes 拒絕「File is too large to read as an image (the limit is 128MB)」；128×10⁶＋1 接受 |
| 縮放 | 2000×2000、2001×2001、9000×9000 → 1932×1932；2400×100 → 1992×83；4000×100 → 2000×50；1900×1900 不縮 |
| 重壓 | 雜訊圖（原始 3～12 MB PNG）→ JPEG 約 0.44～0.51 MB；小圖維持原格式 |
| 動畫 GIF | 68 bytes 兩幀 GIF 原樣送出（大型動畫是否只取首幀未測） |
| 副檔名不符內容 | 「File has an image extension but its content is not a valid PNG/JPEG/GIF/WebP…」 |
| PDF | ≤10 頁以 `document` 區塊整份送；11 頁以上不帶 `pages` → 繪第 1～10 頁並提示用 `pages` |
| `pages` | `1-20` 可；`1-21` 拒絕（maximum of 20 pages）；`0`、`5-1` 拒絕（Invalid pages parameter）；超出總頁數的單頁拒絕；`24-30`（共 25 頁）→ 回 24、25 |
| 無 `pdftoppm` | 「pdftoppm is not installed. Install poppler-utils…」 |
| `pdftoppm` 執行方式 | CC 行程直接啟動（沙箱設定開啟時亦同），子行程環境含 `ANTHROPIC_API_KEY`；輸入走 `/proc/self/fd/3`，`-jpeg -r 100 -cropbox`。**本次沙盒內無法再建巢狀沙箱，「不經沙箱」僅由父行程判定** |
| deny | 存在與不存在的檔同一訊息「File is in a directory that is denied by your permission settings.」 |
| 是否算「已讀」 | 無法區分：此版未讀過的既有 PDF，`Write` 也成功 |

- **PM 裁決（2027-01-01）：`pdftoppm` 子行程清掉憑證類環境變數（lead 同日裁決；ommd 自訂，比 CC 嚴；安全理由：解析不受信任的 PDF 的外部程式不需要憑證，與 D-153 一致）。** AC：啟動 `pdftoppm` 時其環境不含憑證類變數。
- **PM 裁決（2027-01-01，3924e88f8）：採用 FR-321-02／04、NFR-321-02、AC-321-01／03 的修訂（照 CC）。** 條件：不得因此放寬 ommd 現有的 `Read` 限制；現行 `Read` 若已擋某些路徑（例如憑證檔保護），圖片與 PDF 一樣擋。
- 未測：101 頁以上 PDF、大型動畫 GIF、憑證類檔名的額外限制（`.env.png` 與一般圖片相同）。
