//! Non-Unix stand-in for `child_registry`: no exit／signal hooks; children
//! rely on `kill_on_drop` and `McpClientPool::shutdown`.

use std::time::Duration;

pub(crate) const GRACE: Duration = Duration::from_millis(500);

pub(crate) fn register(_pid: u32, _stdin_fd: i32) {}
pub(crate) fn forget_stdin(_pid: Option<u32>) {}
pub(crate) fn unregister(_pid: Option<u32>) {}

/// Never set on this platform: there is no exit hook.
pub fn is_exiting() -> bool {
    false
}

/// No-op on this platform.
pub fn shutdown_all() {}
