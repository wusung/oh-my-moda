//! Task-tracking 工具組（REQ-195）：TaskCreate／TaskGet／TaskUpdate／TaskList。
//!
//! 一工具一檔，持久化由 `task_store` 負責（`~/.ommd/tasks/<name>/<id>.json`、
//! schema_version、tmp＋rename、fc4 鎖）。

pub mod task_create;
pub mod task_get;
pub mod task_list;
pub mod task_store;
pub mod task_update;

#[cfg(test)]
mod tests;
