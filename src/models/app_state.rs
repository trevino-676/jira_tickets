#[derive(Debug, PartialEq, Eq)]
pub enum AppState {
    Normal,
    Editing,
    SelectStatus,
    Info,
    Filters
}
