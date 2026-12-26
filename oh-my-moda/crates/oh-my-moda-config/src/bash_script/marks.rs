//! 代表「外層看不出內容」的代號：內嵌腳本由外層展開後，看不出內容的部分以私人使用區的字元帶入。

/// 私人使用區（第 15 平面）的第一個與最後一個字元。
pub(crate) const FIRST_MARK: u32 = 0xF_0000;
pub(crate) const LAST_MARK: u32 = 0xF_FFFD;

/// 是否為代表看不出內容的代號。
pub(crate) fn is_mark(c: char) -> bool {
    (FIRST_MARK..=LAST_MARK).contains(&u32::from(c))
}
