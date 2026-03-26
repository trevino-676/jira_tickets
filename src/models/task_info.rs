use crate::models::Status;

#[derive(Debug, PartialEq, Eq)]
pub struct TaskInfo {
    pub task_id: i64,
    pub prev_status: Status,
    pub next_status: Status,
    pub create_date: String,
}
