# SA-396 輸入列游標移動與行內編輯：實作設計

- 需求：REQ-335 PR (a)，即 FR-335-01～07、10～15。`Ctrl+Y`、`Alt+Y`、`Ctrl+_` 與中日文詞典斷詞屬 SA-398，輸入歷史屬 SA-397。
- 一張 PR、4 個 commit。路徑以 `oh-my-moda/crates/` 為基準，`cli/`＝`oh-my-moda-cli/`，`ui/`＝`oh-my-moda-ui/`。行號取自 main `c0450131f`。
- 前置 SA-303 已在 main（PR #961，merge `1ca1405f4`），逐鍵讀取的程式確認存在。

## 1. 現況

**按鍵在哪裡處理**

| 時機 | 讀鍵 | 編輯 | 草稿放在哪裡 |
|---|---|---|---|
| 閒置 | `cli/src/interactive/bar_input.rs:201` `read_burst` | `Waiter::feed`(247) → `Editor::feed` | `Waiter.editor` |
| 回合中 | `cli/src/turn_interrupt/esc_watch.rs:156` 存入 pending | `input_queue::absorb`(262) → `Editor::feed` | `stdin_gate` pending 的位元組 |
| 核准選單的文字欄位 | `ui/src/stdin_gate/menu.rs:118` | `Asking::edit`(186) → `menu/field.rs` 的 `Editor` | `Input::Amend`／`Input::Rule` |
| 逐行輸出 | 核心的行緩衝，`cli/src/line_input.rs:35` | 終端自己 | 核心 |

`Editor`（`cli/src/bottom_bar/edit.rs`）只能在結尾增刪。回合中每個週期都把草稿 `to_bytes` 寫回 pending，下一個週期再 `feed`，**所以游標必須能寫進位元組，否則每 100 毫秒就回到結尾**。這是本任務最容易漏掉的地方。

**寬字元的欄位**：`layout::wrap`(136) 逐 `char` 以 `measure_text_width` 計寬，游標固定在文字結尾（`input_rows`，168）。單一全形字不會切成兩半，但組合字元與 emoji 會被當成多個字。

**多列與貼上**：超過 800 字或 3 行的貼上折疊成 `[Pasted text #N +M lines]`，是一個 `Item::Paste`。較短的貼上原樣顯示，但現在也是一個 `Item::Paste`，退格會整段刪除。CC 的短貼上是一般文字（`cc-2.1.357/short-paste-bs.txt`）。

## 2. CC 2.1.357 補充實測

REQ-335 已有單列與多列的主要行為，這裡只測折行邊界。`probe.py`、`run.sh` 在 bwrap 內斷網執行，輸出在 `cc-2.1.357/`。

| 行為 | 結果 | 輸出檔 |
|---|---|---|
| 已在列首再按 Home | 到上一個畫面列的列首 | `home-repeat`、`home-end-hard` |
| 已在列尾再按 End | 到下一個畫面列的列尾 | `home-end-hard`、`words-home-end` |
| 長字串硬折的列按 End | 停在下一列列首（兩個位置是同一個） | `end-repeat` |
| 在空白處折行的列按 End | 停在該空白之前 | `words-home-end` |
| 在軟折行的列首按 `Ctrl+U` | 刪掉上一整列 | `ctrl-u-at-soft-start`、`ctrl-u-words` |
| 在空白折行的列尾按 `Ctrl+K` | 只刪那個空白 | `ctrl-k-words` |
| 折行位置 | 在空白處與全形字之間；單字放不下一列才硬折 | `words-home-end`、`word-wrap-cjk` |
| 捲動 | 游標列盡量在可見範圍正中：`top = clamp(游標列 − 3, 0, 總列數 − 7)`（可見 7 列） | `scroll` |
| 先按 Esc、再按 `b` | 插入 `b`，不是 `Alt+B` | `esc-then-b` |

**結論：游標只需要「第幾個字」一個值，捲動位置由游標算出，兩者都不需要額外狀態。**

`model.py` 以第 3.2 節的規則重播同一組按鍵，比對 121 次按鍵後的游標位置，117 次相同。不同的 4 次都是同一種情形：內容剛好填滿一列後再打空白，CC 把游標移到下一列，本設計停在列尾。不影響文字，接受這個差異。重跑：`python3 -I model.py cc-2.1.357 probe.py`。

## 3. 設計

### 3.1 模組：`ui/src/line_editor/`

選單欄位在 ui crate，cli 相依 ui，所以共用元件（FR-335-13、15）只能放在 ui。NFR-335-02 寫的 `cli/src/line_editor/` 會讓選單欄位用不到，見第 8 節決定 1。

| 檔案 | 內容 | 目標行數 |
|---|---|---|
| `line_editor.rs` | `Token`、`Buffer<T>`：內容、游標、插入、`apply` 分派 | 180 |
| `line_editor/keys.rs` | `Edit` 與按鍵表，一鍵一行 | 90 |
| `line_editor/rows.rs` | 折行、欄位計算（純函式，只看字串） | 130 |
| `line_editor/motion.rs` | 移動 | 150 |
| `line_editor/delete.rs` | 刪除；SA-398 的刪除紀錄從這裡接 | 90 |
| `line_editor/words.rs` | 單字邊界；SA-398 換成詞典時只改這個檔 | 80 |
| `line_editor/caret_mark.rs` | 游標標記的編碼與解析 | 50 |
| 各檔的 `tests.rs` | 單元測試 | |

```rust
/// 輸入內容的一個單位：一般字元，或游標不能停在中間的整塊內容。
pub trait Token: Clone {
    /// 一般字元；整塊內容為 `None`。
    fn as_char(&self) -> Option<char>;
    /// 畫面上的文字。
    fn shown(&self) -> Cow<'_, str>;
}
impl Token for char { /* as_char = Some(*self) */ }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer<T> { items: Vec<T>, caret: usize, /* ↑↓ 要保持的欄位 */ goal: Option<usize> }

impl<T: Token> Buffer<T> {
    pub fn new(items: Vec<T>) -> Self;                 // 游標在結尾
    pub fn items(&self) -> &[T];
    pub fn take(&mut self) -> Vec<T>;                  // 取出全部並清空
    pub fn insert(&mut self, items: Vec<T>);           // 插在游標處，游標移到其後，goal 清除
    pub fn prepend(&mut self, items: Vec<T>);          // 插在最前面，游標仍在相同的兩個字元之間
    pub fn apply(&mut self, edit: Edit, width: usize) -> bool; // false＝內容與游標都沒變
    pub fn text(&self) -> String;                      // 畫面上的文字
    pub fn caret_byte(&self) -> usize;                 // 游標在 `text()` 的位元組位置
    pub fn mark(&self) -> Option<(usize, usize)>;      // 見 3.3；游標在結尾且沒有 goal 時為 None
    pub fn restore(&mut self, after: usize, goal: usize);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Left, Right, Up, Down, RowStart, RowEnd, LineStart, LineEnd, WordLeft, WordRight,
    Backspace, Delete, DeleteBlankWord, DeleteWordLeft, DeleteWordRight, DeleteToRowStart, DeleteToRowEnd,
}
pub fn lookup(key: &[u8]) -> Option<Edit>;             // keys.rs
```

**按鍵表**（`keys.rs` 的 `const KEYS: &[(&[u8], Edit)]`）

| `Edit` | 位元組 |
|---|---|
| `Left`／`Right` | `ESC[D` `ESC O D` `0x02`／`ESC[C` `ESC O C` `0x06` |
| `Up`／`Down` | `ESC[A` `ESC O A`／`ESC[B` `ESC O B` |
| `RowStart`／`RowEnd` | `ESC[H` `ESC[1~` `ESC O H`／`ESC[F` `ESC[4~` `ESC O F` |
| `LineStart`／`LineEnd` | `0x01`／`0x05` |
| `WordLeft`／`WordRight` | `ESC b` `ESC[1;5D` `ESC[1;3D`／`ESC f` `ESC[1;5C` `ESC[1;3C` |
| `Backspace`／`Delete` | `0x7f` `0x08`／`0x04` `ESC[3~` `ESC[3;5~` |
| `DeleteBlankWord` | `0x17` |
| `DeleteWordLeft`／`DeleteWordRight` | `ESC 0x7f` `ESC[127;5u`／`ESC d` |
| `DeleteToRowStart`／`DeleteToRowEnd` | `0x15`／`0x0b` `ESC[3;3~` |

`0x19`、`0x1f`、`ESC y`、`ESC[45;6u` 屬 SA-398，不登記；前兩者與 `ESC[45;6u` 照現況忽略，`ESC y` 照現況插入 `y`。

### 3.2 規則

**字元**：連續的一般字元以 `unicode-segmentation` 切成 grapheme cluster，整塊內容自成一個。移動與刪除前，先把游標對齊到 cluster 結尾，再以 cluster 為單位動作。插入時不對齊，組合字元與 emoji 才能逐碼到達後組成一個字。

**折行**（`rows.rs`）：

```rust
/// 一個畫面列，都是 `text` 的位元組位置。
pub struct Row { pub start: usize, /* End 的目標 */ pub stop: usize, /* 下一列的開頭 */ pub next: usize }
pub fn wrap(text: &str, width: usize) -> Vec<Row>;               // 至少一列
pub fn locate(text: &str, rows: &[Row], caret: usize, width: usize) -> (usize, usize); // （列, 欄）
pub fn visible(text: &str, row: &Row) -> String;                 // Tab 換成一個空白、略過控制字元
pub fn cells(text: &str) -> usize;                               // 每個 cluster 用 UnicodeWidthStr
```

1. `\n` 換列：`stop` 在 `\n` 之前，`next` 在其後。
2. 空白不觸發折行，放不下時留在該列且不顯示，欄位以 `width` 為上限。
3. 可折的位置是空白之後，以及全形字的前後。沒有可折的位置才硬折，折點在 cluster 邊界。
4. 在空白之後折行時，`stop` 是最後一個空白之前；其他折行 `stop == next`。
5. `locate`：游標屬於 `start <= caret` 的最後一列。文字結尾剛好填滿一列時，游標留在該列的第 `width` 欄；右側本來就保留一欄，看得見。

佔位符的文字也照這個規則折行。算出的目標落在佔位符中間時，往左移的取它之前，往右移的取它之後。

**按鍵**（`r`＝游標所在列）：

| 按鍵 | 規則 |
|---|---|
| Home | `caret > r.start` 到 `r.start`，否則到上一列的 `start` |
| End | `caret < r.stop` 到 `r.stop`，否則到下一列的 `stop` |
| `Ctrl+U` | `caret > r.start` 刪 `[r.start, caret)`；否則前一個是 `\n` 就刪它，不是就刪上一整列 |
| `Ctrl+K` | `caret < r.stop` 刪 `[caret, r.stop)`；否則刪下一個 cluster |
| `Ctrl+A`／`Ctrl+E` | 前一個 `\n` 之後／下一個 `\n` 之前 |
| ↑／↓ | 到相鄰的列，取欄位不超過 `goal` 的最右邊位置；該列沒有可停的位置就再往前找。`goal` 在第一次按下時記住，其他按鍵都清除 |
| `Ctrl+W` | 先刪空白（含換行），再刪到前一個空白；佔位符不是空白，整塊刪除（同現況） |
| `Alt+B`／`Alt+F`／`Alt+D`／`Alt+退格` | 單字＝連續的非全形字母數字；每個漢字、假名各一個；佔位符一個；其餘是分隔（含 `_`） |

**捲動**：可顯示列數 `shown = min(max_input, max(3, rows / 2 - 5))`，`top = min(caret_row.saturating_sub(shown / 2), total - shown)`。排隊區可用的空間仍以 `max_input - 實際顯示列數` 計算。終端低於 12 列時 `max_input` 可能小於 3，以 `max_input` 為準。

### 3.3 游標如何跨過週期

- 標記：`ESC[?<游標後的 Token 數>;<goal + 1，沒有為 0>D`。終端不會送出這個序列。
- `to_bytes` 的順序：內容、**標記**、進行中的貼上、未完成的 UTF-8、未完成的 ESC。標記一定在新讀到的位元組之前。
- `Editor::feed` 讀完一個 ESC 序列時，先試 `caret_mark::parse`，再試貼上開始標記，再查按鍵表。數值超出範圍時取最大值，不得 panic。
- 游標在結尾且沒有 `goal` 時不寫標記。空草稿因此仍是空位元組，`has_pending()` 的 9 個呼叫端不受影響。

### 3.4 短貼上改成一般字元（commit 4）

`feed_paste` 收完一段時：

- 超過折疊門檻：`Item::Paste`，同現況。
- 其他：逐字成為 `Item::Char`，含 `\n` 與 Tab。

`to_bytes` 必須把控制字元包進貼上標記，否則 `\n` 下一個週期會被當成 Enter 送出：

- 編號 0 保留給「一律展開成字元」：`ESC[200;0~…ESC[201~`。`next_paste_n` 由 1 起，不會相撞。
- 連續的非 ESC 控制字元包成一段；**每個 ESC 各自包成一段**。使用者刪掉中間的字後，內容可能湊成 `ESC[201~`；若整段一起包，貼上會提早結束，後面的 `\n` 就變成 Enter。

### 3.5 送出（commit 4）

現在送出的行會再經過 `process_stdin_line`（`interactive.rs:618`）。它遇到兩個以上的換行會重新判斷是否為貼上，含 `/` 開頭的列還會拆成多則。短貼上成為字元後，這條路會把一則訊息拆開，所以閒置時改走：

```
Fed::Line(line) → Read::Typed(line.items) → read_stdin_units → Unit::composed(items, paste_state)
```

`Read::Raw` 只留給沒有標記的突發輸入（`bar_input.rs:274`）與 `/usage` 快捷鍵（224）。

`Unit` 另外帶完整內容，`submit` 有它就不再以文字比對展開佔位符。使用者自己打出的 `[Pasted text #1 +12 lines]` 因此是一般文字（FR-335-10）。

## 4. 逐行輸出模式不受影響的理由

逐行模式由核心編輯整行，經 `line_input::next_stdin_line` 讀入，不經過 `Editor`、`layout` 與 `KeyMode`。兩種模式只在切換時交接草稿，只有兩處會把底部區的草稿交給逐行模式：

1. `bottom_bar/resize.rs:80` `give_up`：縮放後放不下底部區，閒置與回合中都經過這裡。
2. `interactive/bar_input.rs:190`：`update_input` 回傳 `false` 之後，才把 `Waiter.editor` 寫回 pending。

兩處都改用 `Editor::to_line_bytes`：不寫游標標記；第一個到最後一個控制字元合成一段貼上並去掉 ESC。含有折疊貼上時維持現在的寫法（逐行模式一行只認一組標記，是既有限制）。

反方向（`resume_turn`、`back_to_bar`）收回的是終端回顯的草稿，沒有標記，游標在結尾，程式不改。`interactive/auto_recap/line_edit.rs` 是逐行模式自己的編輯，也不改。

## 5. Commit

### Commit 1：共用編輯元件，核准選單的文字欄位改用它

| 檔案（目前行數） | 修改 | 呼叫處 |
|---|---|---|
| `ui/Cargo.toml`、`Cargo.lock` | 加 `unicode-segmentation = "1"`、`unicode-width = "0.2"`（cli 已在用） | |
| `ui/src/lib.rs` | 加 `pub mod line_editor;` | |
| `ui/src/line_editor*`（新） | 第 3.1、3.2 節；`caret_mark` 留到 commit 3 | 下列各處 |
| `ui/src/stdin_gate/menu/field.rs`（95） | `Editor` 加 `buffer: Buffer<char>`；`new(single_line: bool, text: &str)`；`feed` 改完後把 `buffer.text()` 寫回 `text`；新增 `caret(&self) -> usize`。`sequence`(42) 讀完序列、`put`(79) 收到控制字元時查 `keys::lookup`，再 `buffer.apply(edit, usize::MAX)` | `menu.rs:198` |
| `ui/src/stdin_gate/menu.rs`（316） | `Shown::Cursor { index, editing: Option<usize> }`，值是游標的位元組位置；`shown`(143) 填入；`Editor::new` 的三處（221、245、250）傳入現有文字 | `menu.rs:115` 的 `host.draw` |
| `cli/src/bottom_bar/menu.rs`（193） | `option`(75) 改用 `fit_around(before, text, caret, width)` 取代 `fit_end`(136)：保證游標看得見，游標處以 `ESC[7m…ESC[27m` 反白（用 `27m`，才不會取消選取列的顏色） | `options`(65) |

欄位的 ↑↓ 維持「換選項」（`classify` 先攔下），`Up`／`Down` 到不了 `Buffer`。

### Commit 2：輸入列依游標位置顯示、折行與捲動

這個 commit 之後游標仍一律在結尾，畫面只有折行位置與可顯示列數會變。

| 檔案（目前行數） | 修改 | 呼叫處 |
|---|---|---|
| `cli/src/bottom_bar/edit.rs`（314） | 新增 `pub struct Shown { pub text: String, pub caret: usize }`（`Default`、`Clone`、`PartialEq`）；`display() -> Shown`；`replay(bytes, width) -> Shown`，前面各行的長度加進 `caret` | `bottom_bar.rs:104、336`、`bar_input.rs:189` |
| `cli/src/bottom_bar/layout.rs`（214） | `Content.input: Shown`；`input_rows`(168) 改為 `(label, &Shown, width, max, draw_caret)`，用 `line_editor::rows`；`compose`(85) 傳入 `max_input.min(input_limit(rows))`；新增 `fn input_limit(rows: u16) -> usize`。游標反白畫在游標所在的 cluster 上，結尾時畫一個空白（同現況） | `compose` |
| `cli/src/bottom_bar.rs`（640） | `update_input(&Shown, …)`(355)，**以整個 `Shown` 比較**，只移動游標也要重畫；`input.clear()`、`is_empty()` 改用 `.text`；`Bar::new` 是 `const fn`，寫 `Shown { text: String::new(), caret: 0 }` | |
| `cli/src/bottom_bar/resize.rs`（218） | 87、126、212 改用 `.text` | |

`layout::wrap` 保留給 `question.rs:30、31`，不改。`paint`(174) 已依 `Layout.caret` 移動終端游標，不必改。

### Commit 3：游標移動與行內編輯

| 檔案（目前行數） | 修改 | 呼叫處 |
|---|---|---|
| `ui/src/line_editor/caret_mark.rs`（新） | `encode(after: usize, goal: usize) -> Vec<u8>`、`parse(seq: &[u8]) -> Option<(usize, usize)>` | `edit.rs` 的 `to_bytes`、`feed_escape` |
| `cli/src/bottom_bar/edit.rs` | `items: Vec<Item>` 改為 `buffer: Buffer<Item>`，加 `width: usize`（預設 `usize::MAX`）與 `with_width(self, width) -> Self`；`impl Token for Item`；刪除 `erase_word`；`utf8::push_byte`／`flush` 先寫進暫存 `Vec` 再 `buffer.insert`（`utf8.rs` 不改）。超過 400 行時把 `to_bytes`、`to_line_bytes` 移到 `edit/bytes.rs` | |
| 同上，`feed`(137) | 控制字元先查 `keys::lookup`；`esc == [ESC]` 且 `lookup(&[ESC, b])` 有值時套用，否則照現況丟掉 ESC。有未完成的 UTF-8 時退格先丟掉它（同現況），其他編輯鍵先 `flush_partial` | |
| 同上，`Ctrl+D` | 空的才回 `Fed::Eof`，否則 `Edit::Delete` | |
| 同上，↑ | `report_up` 且 `apply(Up)` 回傳 `false` 時才回 `Fed::Up`，也就是游標已在第一個畫面列 | `input_queue.rs:151` |
| 同上 | `settle(&mut self)`：`esc == [ESC]` 時清掉；`to_line_bytes(&self) -> Vec<u8>` | `bar_input.rs` `Waiter::feed` 的 `Fed::Pending` 分支（251）；第 4 節的兩處 |
| `cli/src/bottom_bar.rs` | `input_width`(450)：`size.0 == 0`（還沒畫過）時回傳 `usize::MAX`；`load_input`(104) 與 336 把寬度傳給 `replay`；刪除 `fits_one_row`(467)；`take_input_draft`(457) 改回傳 `String` | `bar_input.rs`、`input_queue.rs` |
| `cli/src/bottom_bar/resize.rs` | `give_up`(80) 在判斷 `BUSY` 之前取出 pending，經 `Editor` 轉成 `to_line_bytes` 再放回；pending 含 `\n` 時只轉最後一個 `\n` 之後的部分 | `bottom_bar.rs:120` |
| `cli/src/input_queue.rs`（373） | `absorb`(129) 改為 `(bytes, source, width)`，刪除 `one_row`；不再過濾 `CTRL_D`：遇到 `Fed::Eof(rest)` 就繼續處理 `rest`，結束時草稿為空且最後是 `Eof` 才回傳 `[CTRL_D]`；`Source::Between` 用不回報 ↑ 的 `Editor` | 267、289、354 |
| `cli/src/interactive/bar_input.rs`（314） | 每次 `feed` 前設定 `editor` 的寬度；170 改成比較 `Editor::replay(&typed, …).text`，現在拿畫面文字與位元組比較，有標記或貼上時會把草稿重複一次 | |
| `ui/src/stdin_gate/menu.rs` | `Asking::draft`(227) 不再過濾 `Ctrl+D`；`host.absorb` 之後 pending 若只剩 `[0x04]` 就取出丟棄，否則選單會以為還有草稿 | 109、152、162、170 |

**避免死結**：`load_input`、`show_prompt`、`give_up` 執行時已持有 `bar()` 的鎖，不得呼叫 `bottom_bar::input_width()`（它會再取同一個鎖）。前兩者用 `layout::input_width(&content.label, self.size.0)`，`give_up` 不需要寬度。`input_queue::absorb` 要在取得佇列鎖之前先算好寬度（現況 263 就是如此）。

`edit.rs::replay` 目前也過濾 `0x04`，改為遇到 `Fed::Eof(rest)` 時繼續處理 `rest`。

### Commit 4：短貼上可逐字編輯、送出路徑、文件

| 檔案（目前行數） | 修改 | 呼叫處 |
|---|---|---|
| `cli/src/bottom_bar/edit.rs` | 新增 `pub fn pasted(id: usize, text: String) -> Vec<Item>`（第 3.4 節）；`to_bytes` 依 3.4 節包裝控制字元；`Line.text` 只剩突發路徑使用 | `feed_paste`(237)、`input_queue.rs:184、191`、`restore_input.rs:20` |
| `cli/src/input_queue.rs` | `recall`(208) 的換行改為 `Key::Char('\n')`；新增 `Item::full(&self) -> &str` 回傳 `text` | `queued.rs` `take` |
| `cli/src/restore_input.rs`（32） | `encode`(19) 改用 `edit::pasted` | `put_back`(14) |
| `cli/src/interactive/bar_input.rs` | `Read` 加 `Typed(Vec<Item>)`；278 改回傳它。它也是輸入，92～95 的 `match` 不必改 | `interactive.rs:275` |
| `cli/src/interactive/queued.rs`（154） | `Unit` 加 `full: Option<String>`；新增 `Unit::composed(items: &[Item], paste: &mut PasteState) -> Unit`；`submit`(58) 改為 `(raw, full: Option<&str>, paste, gate)`，有 `full` 時略過 `has_lost_placeholder` 與 `expand_placeholders`；`take`(103) 的 `full` 與 `earlier` 都用 `Item::full` | `interactive.rs:217` |
| `cli/src/interactive.rs`（696） | `read_stdin_units`(258) 回傳 `Option<Vec<Unit>>`，`Read::Typed` 分支呼叫 `Unit::composed`，其他分支包成 `Unit::typed`；203 刪掉 `.map(Unit::typed)`。`interactive_loop` 有 197 行的基準，**不得變長** | `interactive.rs:195` |
| `docs/usage.md:946` | 刪除「輸入列不能用左右鍵…」的限制，新增按鍵表 | |

`Unit::composed` 仍以 `fold_paste` 把長貼上寫入快取，會話恢復才找得到。`paste_draft` 有逐行模式留下的草稿時，改走 `Unit::typed(paste_draft::resume(...))`。

## 6. 安全條文

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 貼上的換行不得變成 Enter | `to_bytes` 的包裝（3.4 節） | U6、E9 |
| 內容湊成貼上結束標記時，不得讓後面的內容變成按鍵 | 每個 ESC 各自包一段 | U6 |
| 貼上內容中的假游標標記不得移動游標 | `feed` 在貼上期間不解析 ESC 序列（139） | U7 |
| 標記的數值過大不得 panic | `caret_mark::parse` 失敗回 `None`，`Buffer::restore` 取上限 | U7 |
| 控制字元不得送到終端 | `rows::visible`；選單欄位維持 `one_line` | U3、既有 `control_characters_never_reach_the_terminal` |
| 不合法的 UTF-8 不得送出（D-185） | `Item::Invalid` 是整塊內容，`Line.invalid` 不變 | 既有 `utf8_tests` |
| 有草稿時的按鍵不得回答核准詢問（FR-316-20） | `Asking::press`(161) 不變；`[0x04]` 清除在 `draft` | E11 |
| 隱藏輸入不得進刪除紀錄 | 本任務沒有刪除紀錄；`secret_prompt` 不使用 `line_editor` | SA-398 |
| 游標標記不得送給模型或顯示出來 | 標記只在 `to_bytes`；第 4 節兩處改用 `to_line_bytes` | E10 |

## 7. 測試

### 單元測試

| 編號 | 位置 | 內容 |
|---|---|---|
| U1 | `line_editor/keys/tests.rs` | 按鍵表的每一列；沒有重複的位元組 |
| U2 | `line_editor/tests.rs` | `你好嗎`、`é`、`👨‍👩‍👧`、`👍🏽`、`❤️`、`🇹🇼🇯🇵`：← 後插入 `X`、退格各一次 |
| U3 | `line_editor/rows/tests.rs` | 把 `cc-2.1.357/` 的 `home-repeat`、`end-repeat`、`ctrl-*`、`words-home-end`、`updown-*`、`word-wrap-cjk` 寫成表格（寬 26），逐鍵比對列與欄 |
| U4 | `line_editor/words/tests.rs` | `src/utils/foo.ts` 連按 `Alt+B`；`foo  bar_baz` 連按 `Alt+F` |
| U5 | `bottom_bar/edit/tests.rs` | 每個按鍵後做一次 `to_bytes` → 新的 `Editor` → `feed`，文字、游標與 `goal` 都相同；同一組按鍵不做這一步的結果作對照 |
| U6 | 同上 | 短貼上 `ESC[20X1~\n/exit\n` 刪掉 `X` 後重播，結果是 `Fed::Pending`，文字不變 |
| U7 | 同上 | `ESC[?99999999999999999999;0D` 與 `ESC[?500;500D` 不 panic；貼上內容含標記時游標不動，同一串位元組不在貼上內時游標會動 |
| U8 | `bottom_bar/layout/tests.rs` | 31 列輸入在 24 列的終端：游標在頭、中、尾都可見，總列數不超過 7 |

### 端到端

用 `d217_support::Sandbox`、`d214_support::{Term, stub}`：PTY 加終端模擬，不需要 tmux。`Term::send` 送按鍵，`screen().cursor()` 取游標，`stub.requests()` 取端點收到的內容。排隊的案例用 `d198_support`（`Stub::release` 可控制回合何時結束，沒有 tmux 時會 SKIP）。新檔依字母序登記在 `tests/it/main.rs`。模擬終端以 `char` 計寬，emoji 只驗端點收到的文字，不驗欄位。

| 編號 | 檔案 | AC | 內容 | 對照 |
|---|---|---|---|---|
| E1 | `sa396_keys.rs` | 01、02、18 | 表格：初始文字、按鍵、送出 `X` 後端點收到的文字；每種控制序列一列 | 同一段文字不按移動鍵，`X` 在結尾 |
| E2 | 同上 | 03 | 有內容時在結尾按兩次 `Ctrl+D`：內容不變、沒有 `Press Ctrl-D again`、行程還在 | 清空後按一次 `Ctrl+D`，提示會出現 |
| E3 | 同上 | 08 | 六種字元；`你好嗎` 按 ← 後游標在第 6 欄（0 起算，提示符佔 2 欄） | 不按 ← 時在第 8 欄 |
| E4 | `sa396_rows.rs` | 04、05 | 寬 30 欄的 `Ctrl+A`、Home、`Ctrl+U`、`Ctrl+E`、End、`Ctrl+K`；三個邏輯列連按 `Ctrl+U`。`Ctrl+Y` 的步驟留給 SA-398 | 寬 80 欄（不折行）時，一次 `Ctrl+U` 清掉整行 |
| E5 | 同上 | 06、13、14 | ↑ 兩次回到原欄位；80×24 輸入 31 列後 ↑ 30 次，分隔線與狀態列的列號不變；剛好填滿、多一字、少一字、全形字在列尾 | |
| E6 | 同上 | 16 | 游標在行中，寬度 30 → 60 → 30，再輸入 `X` | 不縮放，結果相同 |
| E7 | `sa396_turn.rs` | 15 | 回合中把游標移到 `hello world` 中間，**至少等 3 個監看週期（300 毫秒）**，回合結束後輸入 `Z` 並送出 | 閒置時做同樣的操作，端點收到的文字相同 |
| E8 | 同上 | 20 | 回合中有一則排隊：草稿兩列、游標在第二列，按一次 ↑ 只移動游標、佇列不變；再按一次才取回 | 兩次 ↑ 是同一個案例的前後步驟 |
| E9 | `sa396_paste.rs` | 11、12 | 12 行的貼上：← 跨過、退格整塊刪除、送出全文；兩行的貼上可逐字刪除；貼上 `a\n/exit` 後在中間編輯再送出，端點收到**一則** | 逐行打 `a`、Enter、`/exit`、Enter，行程結束 |
| E10 | `sa396_turn.rs` | 12 | 回合中游標在行中，縮到放不下底部區，補字後按 Enter：端點與畫面都沒有 `[?` 或 `ESC` | 沒縮放時同樣操作，補的字在行中 |
| E11 | `sa396_field.rs` | 17 | 核准選單的附加說明：`Ctrl+A`、→、`Ctrl+K` 後送出，工具結果是編輯後的文字；輸入列有草稿時按 `Ctrl+D` 清空，選單可再回答 | 不編輯直接送出，收到原文 |
| E12 | `sa396_paste.rs` | 10 | 先貼上 12 行並送出，再**逐字打出**同樣的 `[Pasted text #1 +12 lines]`：端點收到字面文字 | 同一會話內第一則收到全文 |

NFR-335-01（1 萬字元、50 毫秒）：在 `sa396_rows.rs` 送入 1 萬字元，等畫面穩定後量單次 ← 到游標改變的時間，取 20 次的中位數。CI 上只印出數值，門檻設 200 毫秒以免誤報；50 毫秒由 qa 在部署版實測。

### 要修改的既有測試

| 測試 | 原因 |
|---|---|
| `bottom_bar/edit/tests.rs` 的 `split_utf8_and_escape_sequences`、`paste_is_one_item_and_survives_round_trip` | `ESC b` 成為 `Alt+B`；短貼上不再整段刪除 |
| `input_queue/tests.rs` 的 `Session::feed`、`recall_puts_items_before_the_draft` | `absorb` 簽章；多列時 ↑ 改為移動游標，到第一列才取回 |
| `bottom_bar/menu/tests.rs`、`stdin_gate/menu/tests.rs`、`stdin_gate/tests/terminal/approval_menu.rs` | `Shown::Cursor.editing` 的型別 |
| `stdin_gate/menu/field/tests.rs` 的 `typed` | `Editor::new` 簽章；斷言不改 |

其他既有測試失敗時先當成回歸處理，不得改斷言。

### 建議執行的既有測試

以 `scripts/py/quick_test.py` 逐一執行。過濾字串都確認有測試，數字是目前 `#[test]` 的個數。

- cli 整合測試：`req285`(33)、`d198`(26)、`sa201`(9)、`ac201`(2)、`sa210`(26)、`d252`(9)、`d211`(3)、`d325`(1)、`sa355`(59)
- cli 單元測試：`input_queue`(15)、`bottom_bar`(43)、`restore_input`(3)
- ui 單元測試：`stdin_gate`(43)

## 8. 需要 lead 決定

每項都附預設做法；沒有回覆時 swe 照預設做。

1. **模組位置**：預設放 `ui/src/line_editor/`，請 sa 把 NFR-335-02 的路徑一併改掉。
2. **折行改為在空白處折**：預設採用。與 CC 相同，AC-335-04 的「End 到第一列結尾」在逐字折行下，游標會顯示在第二列列首。
3. **↑ 取回排隊的條件**：預設為「游標在第一個畫面列」，與 FR-308-05 的文字相同。現在的程式是「輸入只有一列」。
4. **AC-335-17**：AskUserQuestion 還在 SA-187 的分支，它的 `question_card/state.rs` 有另一套只支援左右鍵的游標。預設以核准選單的附加說明欄位驗收；後合入的一方把 `question_card` 改用 `Buffer<char>`，請先通知 swe-20262780。
5. **AC-335-19（重新綁定）**：`config` 的按鍵解析器 `KeyResolver` 在 main 沒有呼叫端，本任務無法驗收。預設移到 SA-098；接點是 `keys::lookup` 之前的一處。
6. **回合中的輸入法位置**：回合中終端游標停在對話區並隱藏，輸入列的游標是畫出來的，候選字視窗不會出現在輸入列。FR-335-11 的這一點只在閒置時成立。預設列為已知限制，不在本任務處理。

## 9. 會改變的既有行為

- `Ctrl+U` 只刪到畫面列開頭，不再清除整行（FR-335-03）。
- 短貼上可逐字刪除，不再一次刪掉整段。
- 輸入列在空白處折行，最多顯示「終端列數一半減 5」列；80×24 由最多 15 列減為 7 列。
- 回合中有草稿時，`Ctrl+D` 會刪除游標後的字，不再忽略。
- `Alt+B`、`Alt+F`、`Alt+D` 不再插入字母。其他 `Alt+字母` 仍插入該字母（AC-285-09）；CC 會忽略，差異保留。
- `!` 開頭的內容仍是一般文字，游標可以移到 `!` 前面；`!` 模式屬 REQ-313，尚未實作。

## 10. 排除的方案

| 方案 | 理由 |
|---|---|
| 回合中另開全域變數存游標 | pending 與游標分兩處存放，讀鍵執行緒、選單與佇列都會改 pending，容易不一致 |
| 把 `Editor` 本身改成跨執行緒共用狀態 | 最乾淨，但要改 pending 的 20 多個呼叫端與詢問的保留區，超過一張 PR |
| 記錄游標在折行處屬於上一列或下一列 | CC 沒有這個行為（`end-repeat`） |
| 捲動位置存成狀態 | CC 由游標位置算出（`scroll`） |
| 沿用 `ui/src/vim_mode.rs` 的 `VimEditor` | main 沒有呼叫端，沒有折行、整塊內容與多列；SA-097 之後改用本元件 |
| 使用 `rustyline`、`reedline` 等套件 | 自行控制終端，與固定底部區衝突 |

## 11. 給 swe 的檢查項目

- 送審前以 `rg` 確認下列名稱在非測試程式都有呼叫處：`caret_mark::encode`、`caret_mark::parse`、`to_line_bytes`（兩處）、`settle`、`input_limit`、`fit_around`、`Unit::composed`、`Item::full`。
- 先寫 E7，並確認它在「`to_bytes` 不寫標記」時會失敗。
- `.rs` 不超過 800 行、函式不超過 100 行；`feed` 加入查表後要拆出 `feed_key`。
- SA-357（多行輸入）改同一層，不同時派。後合入的一方要補測「在行中按 `Ctrl+J`」。
