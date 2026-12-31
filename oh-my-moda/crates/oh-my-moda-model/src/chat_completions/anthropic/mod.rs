//! Anthropic Messages 協定的轉換（REQ-326 FR-326-05、09、13）。純函式與解碼器，尚未接線。
//!
//! PR 2 接上 `Protocol` 後移除下面的 `allow`。
#![cfg_attr(not(test), allow(dead_code))]

mod events;
mod pages;
mod recover;
mod request;
