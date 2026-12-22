//! 工作中進度列：`✻ Thinking… (2m 5s · ↓ 2.1k tokens)`（REQ-207 FR-207-05）。

use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder};
use std::time::Instant;

pub(super) struct Progress {
    started: Instant,
    recorder: Option<HistoryRecorder>,
    /// turn 開始前紀錄已有的輸出 token。
    base: u64,
    /// 上次取樣的（經過秒數, 本 turn 輸出 token）。
    sample: Option<(u64, u64)>,
}

impl Progress {
    pub(super) fn new(recorder: Option<HistoryRecorder>) -> Self {
        let base = recorder.as_ref().map_or(0, output_tokens);
        Self { started: Instant::now(), recorder, base, sample: None }
    }

    /// 目前的進度列文字；token 數每秒最多重算一次。
    pub(super) fn line(&mut self) -> String {
        let secs = self.started.elapsed().as_secs();
        let tokens = match self.sample {
            Some((at, tokens)) if at == secs => tokens,
            _ => self.recorder.as_ref().map_or(0, output_tokens).saturating_sub(self.base),
        };
        self.sample = Some((secs, tokens));
        format_line(secs, tokens)
    }
}

pub(super) fn format_line(secs: u64, tokens: u64) -> String {
    let time = if secs >= 60 { format!("{}m {}s", secs / 60, secs % 60) } else { format!("{secs}s") };
    format!("✻ Thinking… ({time} · ↓ {:.1}k tokens)", tokens as f64 / 1000.0)
}

fn output_tokens(recorder: &HistoryRecorder) -> u64 {
    let used = |e: &HistoryEntry| match e {
        HistoryEntry::Assistant { usage: Some(u), .. } => u.output_tokens,
        _ => 0,
    };
    recorder.snapshot().iter().map(used).sum()
}
