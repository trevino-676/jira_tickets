use crate::models::{Status, Task, TaskInfo};
use rusqlite::{Connection, Result};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let db = Database { conn };
        db.init()?;
        Ok(db)
    }

    fn init(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            status TEXT NOT NULL,
            story_points INTEGER DEFAULT 0,
            start_date DATETIME DEFAULT CURRENT_TIMESTAMP,
            update_date DATETIME DEFAULT CURRENT_TIMESTAMP,
            end_date DATETIME DEFAULT NULL)",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS info (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                task_id INTEGER NOT NULL,
                prev_status TEXT NOT NULL,
                next_status TEXT NOT NULL,
                created_date DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (task_id) REFERENCES tasks(id)
            )",
            [],
        )?;
        Ok(())
    }

    pub fn add_task(&self, name: &str, status: Status) -> Result<()> {
        if name.trim().is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Name cannot be empty".to_string(),
            ));
        }

        let str_status: String = format!("{}", status);
        self.conn.execute(
            "INSERT INTO tasks (name, status) VALUES (?1, ?2)",
            [name, &str_status],
        )?;
        Ok(())
    }

    pub fn get_tasks(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT
                id,
                name,
                status,
                story_points,
                start_date,
                IFNULL(end_date, ''),
                update_date
            FROM tasks ORDER BY start_date ASC",
        )?;
        let tasks = stmt.query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                name: row.get(1)?,
                status: row.get(2)?,
                story_points: row.get::<_, i32>(3)?,
                start_date: row.get(4)?,
                end_date: row.get(5)?,
                update_date: row.get(6)?,
            })
        })?;

        tasks.collect()
    }

    pub fn get_tasks_paginated(&self, page: u32, page_size: u32) -> Result<Vec<Task>> {
        let offset = page * page_size;
        let mut stmt = self.conn.prepare(
            "SELECT
            id,
            name,
            status,
            story_points,
            start_date,
            IFNULL(end_date, ''),
            update_date
        FROM tasks
        ORDER BY
            CASE status
                WHEN 'WIP' THEN 1
                WHEN 'Revision' THEN 2
                WHEN 'Selected' THEN 3
                WHEN 'Done' THEN 4
            END,
            start_date ASC
        LIMIT ?1 OFFSET ?2",
        )?;

        let tasks = stmt.query_map([page_size, offset], |row| {
            Ok(Task {
                id: row.get(0)?,
                name: row.get(1)?,
                status: row.get(2)?,
                story_points: row.get::<_, i32>(3)?,
                start_date: row.get(4)?,
                end_date: row.get(5)?,
                update_date: row.get(6)?,
            })
        })?;

        tasks.collect()
    }

    pub fn count_tasks(&self) -> Result<u32> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM tasks", [], |row| row.get(0))?;
        Ok(count as u32)
    }

    pub fn update_status(&self, id: i64, prev_status: Status, status: Status) -> Result<()> {
        if status == Status::Done {
            let row_affected = self.conn.execute(
                "UPDATE tasks SET status = ?1, end_date = strftime('%Y-%m-%d %H:%M:%S', 'now') WHERE id = ?2",
                [&format!("{}", status), &id.to_string()],
            )?;
            if row_affected == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
        } else {
            let row_affected = self.conn.execute(
                "UPDATE tasks SET status = ?1, update_date = strftime('%Y-%m-%d %H:%M:%S', 'now') WHERE id = ?2",
                [status.as_ref(), &id.to_string()],
            )?;
            if row_affected == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
        }

        self.conn.execute(
            "INSERT INTO info (task_id, prev_status, next_status) VALUES (?1, ?2, ?3)",
            [&id.to_string(), prev_status.as_ref(), status.as_ref()],
        )?;

        Ok(())
    }

    pub fn get_task_by_id(&self, id: i64) -> Result<Option<Task>> {
        let mut stmt = self.conn.prepare(
            "SELECT
                id,
                name,
                status,
                story_points,
                start_date,
                IFNULL(end_date, ''),
                update_date
            FROM tasks WHERE id = ?1",
        )?;
        let mut rows = stmt.query([id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Task {
                id: row.get(0)?,
                name: row.get(1)?,
                status: row.get(2)?,
                story_points: row.get::<_, i32>(3)?,
                start_date: row.get(4)?,
                end_date: row.get(5)?,
                update_date: row.get(6)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn update_story_point(&self, id: i64, points: String) -> Result<()> {
        let affected_rows = self.conn.execute(
            "UPDATE tasks SET story_points = ?1 WHERE id = ?2",
            [points, id.to_string()],
        )?;

        if affected_rows == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }

        Ok(())
    }

    pub fn get_task_info(&self, task_id: i64) -> Result<Vec<TaskInfo>> {
        let mut statement = self.conn.prepare(
            "SELECT
                prev_status,
                next_status,
                datetime(created_date, 'localtime')
            FROM info
            WHERE task_id = ?1
            ORDER BY created_date DESC",
        )?;

        let task_info = statement.query_map([task_id], |row| {
            Ok(TaskInfo {
                task_id: task_id,
                prev_status: row.get(0)?,
                next_status: row.get(1)?,
                create_date: row.get(2)?,
            })
        })?;

        task_info.collect()
    }

    pub fn get_task_by_dates(
        &self,
        from: String,
        to: String,
        page: u32,
        page_size: u32,
    ) -> Result<Vec<Task>> {
        let mut statement = self.conn.prepare(
            "SELECT
                id,
                name,
                status,
                story_points,
                start_date,
                IFNULL(end_date, ''),
                update_date
            FROM tasks
            WHERE
                update_date BETWEEN ?1 AND ?2
            ORDER BY
                CASE status
                    WHEN 'WIP' THEN 1
                    WHEN 'Revision' THEN 2
                    WHEN 'Selected' THEN 3
                    WHEN 'Done' THEN 4
                END,
                start_date ASC
            LIMIT ?3 OFFSET ?4",
        )?;

        let offset = page * page_size;
        let tasks =
            statement.query_map([from, to, page_size.to_string(), offset.to_string()], |row| {
                Ok(Task {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    status: row.get(2)?,
                    story_points: row.get::<_, i32>(3)?,
                    start_date: row.get(4)?,
                    end_date: row.get(5)?,
                    update_date: row.get(6)?,
                })
            })?;
        tasks.collect()
    }

    #[cfg(test)]
    fn set_update_date_for_test(&self, id: i64, date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET update_date = ?1 WHERE id = ?2",
            [date, &id.to_string()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_db() -> Database {
        Database::new(":memory:").expect("Failed to create in-memory database")
    }

    #[test]
    fn test_database_initialization() {
        let db = create_test_db();
        let todos = db.get_tasks().expect("Failed to get tasks");
        assert!(todos.is_empty());
    }

    #[test]
    fn test_add_task() {
        let db = create_test_db();
        db.add_task("MST2-1313", Status::WIP)
            .expect("Cannot add new task");

        let task = db.get_tasks().expect("Failed to get tasks");
        assert_eq!(task.len(), 1);
        assert_ne!(task[0].start_date, "");
    }

    #[test]
    fn test_update_task_done() {
        let db = create_test_db();
        db.add_task("MST2-1313", Status::Selected)
            .expect("Cannot add new task");

        let mut tasks = db.get_tasks().expect("Failed to get tasks");
        db.update_status(tasks[0].id, Status::Selected, Status::Done)
            .expect("Failed to update tasks");
        tasks = db.get_tasks().expect("Failed to get tasks");

        assert_ne!(tasks[0].end_date, "");
        assert_eq!(tasks[0].status, format!("{}", Status::Done));
    }

    #[test]
    fn test_update_task() {
        let db = create_test_db();
        db.add_task("MST2-1313", Status::Selected)
            .expect("Cannot add new task");

        let mut tasks = db.get_tasks().expect("Failed to get tasks");
        db.update_status(tasks[0].id, Status::Selected, Status::WIP)
            .expect("Failed to update tasks");
        tasks = db.get_tasks().expect("Failed to get tasks");

        assert_eq!(tasks[0].status, format!("{}", Status::WIP));
    }

    #[test]
    fn test_count_tasks() {
        let db = create_test_db();
        db.add_task("test", Status::Selected)
            .expect("Failed to add new task");
        db.add_task("test2", Status::Selected)
            .expect("Failed to add new task");

        let total = db.count_tasks().expect("Failed to get tasks count");
        assert_eq!(total, 2);
    }

    // Helpers for date filter tests
    fn today_range() -> (String, String) {
        let today: String = db_now_str();
        // from = start of today, to = end of today
        let date_part = &today[..10]; // "YYYY-MM-DD"
        (
            format!("{} 00:00:00", date_part),
            format!("{} 23:59:59", date_part),
        )
    }

    fn db_now_str() -> String {
        // Ask SQLite for the current timestamp in the same format it uses internally
        let conn = Connection::open(":memory:").unwrap();
        conn.query_row(
            "SELECT strftime('%Y-%m-%d %H:%M:%S', 'now')",
            [],
            |row| row.get::<_, String>(0),
        )
        .unwrap()
    }

    fn future_range() -> (String, String) {
        (
            "2099-01-01 00:00:00".to_string(),
            "2099-12-31 23:59:59".to_string(),
        )
    }

    fn past_range() -> (String, String) {
        (
            "2000-01-01 00:00:00".to_string(),
            "2000-12-31 23:59:59".to_string(),
        )
    }

    #[test]
    fn test_filter_tasks_returns_tasks_in_range() {
        let db = create_test_db();
        db.add_task("TASK-001", Status::Selected)
            .expect("Failed to add task");
        db.add_task("TASK-002", Status::WIP)
            .expect("Failed to add task");

        let (from, to) = today_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter tasks");

        assert_eq!(tasks.len(), 2);
    }

    #[test]
    fn test_filter_tasks_returns_empty_when_out_of_range() {
        let db = create_test_db();
        db.add_task("TASK-001", Status::Selected)
            .expect("Failed to add task");

        let (from, to) = past_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter tasks");

        assert!(tasks.is_empty());
    }

    #[test]
    fn test_filter_tasks_reflects_updated_date() {
        let db = create_test_db();
        db.add_task("TASK-001", Status::Selected)
            .expect("Failed to add task");

        let all = db.get_tasks().expect("Failed to get tasks");
        db.update_status(all[0].id, Status::Selected, Status::WIP)
            .expect("Failed to update status");

        let (from, to) = today_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter tasks");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].status, format!("{}", Status::WIP));
    }

    #[test]
    fn test_filter_tasks_excludes_tasks_outside_range() {
        let db = create_test_db();
        db.add_task("TASK-IN-RANGE", Status::Selected)
            .expect("Failed to add task");
        db.add_task("TASK-OUT-OF-RANGE", Status::WIP)
            .expect("Failed to add task");

        // Move TASK-OUT-OF-RANGE's update_date to the past manually
        let all = db.get_tasks().expect("Failed to get tasks");
        let out_of_range = all.iter().find(|t| t.name == "TASK-OUT-OF-RANGE").unwrap();
        db.set_update_date_for_test(out_of_range.id, "2000-06-15 12:00:00")
            .expect("Failed to set past date");

        let (from, to) = today_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter tasks");

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].name, "TASK-IN-RANGE");
    }

    #[test]
    fn test_filter_tasks_pagination() {
        let db = create_test_db();
        for i in 0..5 {
            db.add_task(&format!("TASK-{:03}", i), Status::Selected)
                .expect("Failed to add task");
        }

        let (from, to) = today_range();

        let page0 = db
            .get_task_by_dates(from.clone(), to.clone(), 0, 2)
            .expect("Failed to filter page 0");
        let page1 = db
            .get_task_by_dates(from.clone(), to.clone(), 1, 2)
            .expect("Failed to filter page 1");
        let page2 = db
            .get_task_by_dates(from, to, 2, 2)
            .expect("Failed to filter page 2");

        assert_eq!(page0.len(), 2);
        assert_eq!(page1.len(), 2);
        assert_eq!(page2.len(), 1);
    }

    #[test]
    fn test_filter_tasks_empty_db() {
        let db = create_test_db();
        let (from, to) = today_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter empty db");
        assert!(tasks.is_empty());
    }

    #[test]
    fn test_filter_tasks_future_range_returns_nothing() {
        let db = create_test_db();
        db.add_task("TASK-001", Status::Selected)
            .expect("Failed to add task");

        let (from, to) = future_range();
        let tasks = db
            .get_task_by_dates(from, to, 0, 50)
            .expect("Failed to filter tasks");

        assert!(tasks.is_empty());
    }
}
