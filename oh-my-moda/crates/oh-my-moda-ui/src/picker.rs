//! 選單元件（SA-304 批 B1；REQ-286 FR-286-01～04）：純函式，不碰終端、stdin 與時鐘。
//!
//! 清單附在輸入列上方的呼叫端只用 [`List`]；獨占畫面的命令用 [`Screen`]。

mod keys;
mod list;
mod screen;
mod text;

pub use keys::{Key, keys};
pub use list::{Item, List};
pub use screen::{Event, Screen, Tabs};

#[cfg(test)]
mod tests;
