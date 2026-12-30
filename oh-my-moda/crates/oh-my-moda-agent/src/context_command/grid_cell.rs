//! Grid cell rendering for `/context` network mode.
//! Each cell is padded/truncated by *display width* (CJK = 2 columns,
//! ANSI colour codes ignored) so every row is exactly `GRID_WIDTH` (62)
//! columns wide.

use console::{Alignment, pad_str, truncate_str};

/// Inner content width of a grid row: `GRID_WIDTH` (62) minus the two `║`
/// borders.
const CONTENT_WIDTH: usize = 60;

/// 左對齊欄位：`║` + 內容（依顯示寬度補齊到 60 欄，超過則以 `…` 截斷）+ `║`，
/// 整行顯示寬度剛好 62 欄。
pub(super) fn row(content: &str) -> String {
    let padded = fit(content, CONTENT_WIDTH, Alignment::Left);
    format!("║{}║", padded)
}

/// 置中的標題列：`║` + 內容（依顯示寬度置中於 60 欄）+ `║`。
pub(super) fn row_center(content: &str) -> String {
    let padded = fit(content, CONTENT_WIDTH, Alignment::Center);
    format!("║{}║", padded)
}

/// 依顯示寬度左對齊並截斷到 `width` 欄（超過以 `…` 結尾），供欄位內
/// 對齊使用（如類別 label 17 欄、逐項明細名稱 38 欄），使 `│` 與
/// 後續欄位在 CJK 環境下仍對齊。
pub(super) fn pad_cell(text: &str, width: usize) -> String {
    fit(text, width, Alignment::Left)
}

/// 依顯示寬度對齊並補齊到 `width` 欄：超過時以 `…` 截斷，未超過時只補齊（不加
/// 省略號）。console 的 `pad_str(..., Some("…"))` 會在內容剛好等於寬度時仍截斷並
/// 加上 `…`（導致右框內縮），故未超過時一律用 `pad_str(..., None)` 僅補齊；超過
/// 時先 `truncate_str` 再補齊，確保傳回結果的 `measure_text_width` 恰好為 `width`。
fn fit(text: &str, width: usize, align: Alignment) -> String {
    let text_w = console::measure_text_width(text);
    let result = if text_w > width {
        let truncated = truncate_str(text, width, "…").into_owned();
        pad_str(&truncated, width, align, None).into_owned()
    } else {
        pad_str(text, width, align, None).into_owned()
    };
    // 最後一次保險：全形字跨界截斷後可能不足寬度，再以空白補齊。
    if console::measure_text_width(&result) < width {
        pad_str(&result, width, align, None).into_owned()
    } else {
        result
    }
}
