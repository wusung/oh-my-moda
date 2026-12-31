//! 檢查點與會話紀錄的接點（SA-199）。

use super::{HistoryRecorder, timestamp};
use crate::checkpoint::Checkpoints;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use uuid::Uuid;

impl HistoryRecorder {
    /// 啟用檔案快照；`dir` 是 `<sessions>/<session-id>/checkpoints`。不保存的會話不啟用。
    pub fn with_checkpoints(mut self, dir: PathBuf) -> Self {
        if self.file_ok {
            self.checkpoints = Some(Arc::new(Mutex::new(Checkpoints::open(dir))));
        }
        self
    }

    /// 回合的第一則訊息之前呼叫。`typed` 是輸入列原文，與送出的 `sent` 不同時才寫進紀錄。
    /// 快照失敗只警告，回合照常進行。
    pub fn mark_checkpoint(&self, typed: &str, sent: &str) {
        if self.checkpoints.is_none() {
            return;
        }
        let id = Uuid::new_v4();
        let mut line = serde_json::json!({"type": "checkpoint", "id": id});
        if typed != sent {
            line["prompt"] = typed.into();
        }
        self.append_line(&timestamp::stamp(&line.to_string()));
        self.checkpointing(|points| points.begin(id));
    }

    /// 編輯 `path` 之前保存目前版本。
    pub(crate) fn checkpoint_before_edit(&self, path: &Path) {
        self.checkpointing(|points| points.before_edit(path));
    }

    fn checkpointing(&self, run: impl FnOnce(&mut Checkpoints) -> io::Result<()>) {
        let Some(shared) = &self.checkpoints else { return };
        let mut points = shared.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(e) = run(&mut points) {
            if points.warn_once() {
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: file checkpoint not saved: {e}"));
            }
        }
    }
}
