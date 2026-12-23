**Task ID:** D-192（規格：`autoMode` 的 `$defaults` 與各來源合併）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** Medium。D-119 等本項與 D-191。
**Background:** 你在 D-191 Reply 第 4 點提報的兩項落差，PM 已核對屬實，合併登錄為 D-192：
- `$defaults`：v0.10.0-rc.6 實測，`allow: ["$defaults","USER-AL"]` 原樣輸出字串 `$defaults`，內建規則消失。
- 合併：`layer_merge.rs` 的 `overlay_managed` 以 managed 的整個 `autoMode` 取代使用者層。CC 文件（https://code.claude.com/docs/en/auto-mode-config ）寫明各來源的項目合併，使用者可以增加，但不能移除 managed 提供的項目。

**Scope：** 在 REQ-067 新增條文與 AC，並以本機 CC 實測下列情況（managed 無法實測時，以文件為準並註明）：
1. `$defaults` 在四個類別各自展開的位置、重複出現時的結果；某類別沒有寫 `$defaults` 時，該類別的內建規則是否全部被取代；空陣列的結果。
2. 使用者層、`--settings`、managed 同時設定同一類別時的合併順序與重複項目處理；只有其中一層寫 `$defaults` 時的結果。
3. `auto-mode config`、`critique`、`reset` 在上述情況的輸出。所有讀取處共用同一份合併結果，D-119 直接使用。

**Constraints:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文與 AC 已 commit，Reply 寫明實測結果與 commit，並通知 pm。

## Reply

**Done：** 條文已提交 `0644c750a`（sa，2026-12-23），待 PM 採用。REQ-067 新增 FR-067-09～12、AC-067-11～16，FR-067-01 註明整組取代只限沒有 `$defaults` 時。

**實測（CC 2.1.357，完整對照表在 REQ-067 的 D1～D14）：** managed 也實測了，以 `bwrap` 在獨立命名空間掛入假的設定檔，沒有寫入真實 `/etc`。

1. **`$defaults`**
   - 四個類別都在原位置展開；重複出現時只展開第一個。
   - 沒有寫 `$defaults`：該類別的內建規則全部被取代。
   - 空陣列：等同沒設，仍用內建規則。
   - 只認完全相同的 `$defaults`；大小寫不同或前後有空白時當作一般規則。
2. **合併**
   - 順序是使用者層、`--settings`、managed，依序串接，不去重。
   - 任何一層寫了 `$defaults`，內建規則就會加入，位置在第一次出現處。
   - 某層是空陣列，不影響其他層。
3. **子命令**
   - `config`：輸出合併並展開後的結果。
   - `critique`：請求標明自訂規則是加入還是取代內建規則；只有 `[]` 或 `["$defaults"]` 時不送請求。
   - `reset`：只改使用者檔，列出移除的項目數；managed 或 `--settings` 有規則時，說明它們仍然有效。

**給 D-119：** CC 把未展開的 `$defaults` 送到伺服器，由伺服器展開。ommd 沒有伺服器端分類器，必須先展開再送。FR-067-10 規定三處共用同一份結果；分類器部分的驗收是 AC-067-14。

**實作注意：** 目前 `layer_merge.rs` 的陣列合併會去重，`overlay_managed` 會整組取代，兩者都要改；`critique` 目前遇到空陣列也會送請求。
