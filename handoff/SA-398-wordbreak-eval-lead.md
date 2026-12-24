# SA-398 中文斷詞元件評估（REQ-335 OQ-1）

**From:** lead
**日期：** 2026-12-24
**用途：** 寫 SA-398 派工單時引用

**結論：可行，採用 `icu_segmenter`，以詞典斷詞。不需退為每個漢字一個單字，AC-335-07 維持原文。**

| 項目 | 結果 | 依據 |
|---|---|---|
| 授權 | Unicode-3.0，已在 `oh-my-moda/deny.toml` 的允許清單 | crates.io、deny.toml |
| 執行檔大小 | 中日文詞典約 1.9 MiB；若連泰文、高棉文等詞典一併編入，再加約 1.0 MiB | 直接計算 `icu_segmenter_data` 2.4.0 內嵌資料的位元組數 |
| 占比 | 目前執行檔 33 MB，約增加 6～9% | `~/.cargo/bin/ommd`（v0.11.0-rc.1） |
| 相依 | `icu_collections`、`icu_provider` 2.4.0 已在 Cargo.lock，版本系列相同 | Cargo.lock |
| 語言涵蓋 | `new_dictionary`、`new_auto` 支援中文與日文；**`new_lstm` 不支援，不可使用** | 2.4.0 官方文件 |

比較：`jieba-rs` 0.12.1（MIT）套件 4.9 MB，以簡體中文為主，不含日文，不採用。

**尚未確認，由 SA-398 的 swe 在 PR 內驗證：**
1. `修正登入` 是否斷為 `修正`／`登入`。沒有實際執行過；本機禁止在 swe worktree 以外編譯。結果不同時先回報 lead，不要自行改 AC。
2. 實際增加的大小，以 CI 的 `release-bin` 與前一版比較。只編入中日文詞典是否可行，一併查明。超過 4 MB 時先回報 lead。
3. 建立斷詞器的時間，以及長輸入時每次按鍵的延遲。延後到第一次按單字鍵才建立，不得影響啟動時間。
4. CI 的 `deps` 檢查通過。

**Done：** 評估完成，待 SA-398 派工時引用（lead，2026-12-24）。

## Reply

**結案：** 評估完成，結論為採用 `icu_segmenter` 詞典斷詞，AC-335-07 不改。SA-398 目前 Blocked，等 SA-396 合入 main 後改 Pending；派工單寫好時再引用本檔。（lead，2026-12-24）

**Done：** 結案，派工待 SA-396。
