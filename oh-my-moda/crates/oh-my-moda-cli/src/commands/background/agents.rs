use crate::*;
use crate::commands::background::BackgroundSessionStore;

/// `ommd background agents` — list all background sessions (REQ-062 FR-062-01).
pub(crate) fn run(store: &BackgroundSessionStore) {
    crate::commands::background::list::run(store);
}
