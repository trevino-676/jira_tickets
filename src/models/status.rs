use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use strum::{AsRefStr, Display, EnumString};

#[derive(Debug, PartialEq, Eq, AsRefStr, EnumString, Display)]
pub enum Status {
    WIP,
    Selected,
    Revision,
    Done,
}

impl FromSql for Status {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "WIP" => Ok(Status::WIP),
            "Selected" => Ok(Status::Selected),
            "Revision" => Ok(Status::Revision),
            "Done" => Ok(Status::Done),
            s => Err(FromSqlError::Other(format!("Invalid status: {}", s).into())),
        }
    }
}
