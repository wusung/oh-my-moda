use crate::*;
use crate::commands::background::BackgroundSessionStore;
use super::stop;

/// `ommd background kill <id>` — alias for stop (REQ-062: `stop|kill <id>`).
pub(crate) fn run(id: String, store: &BackgroundSessionStore) {
    stop::run(id, store);
}
