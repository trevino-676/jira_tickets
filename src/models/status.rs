use strum::{AsRefStr, Display, EnumString};

#[derive(Debug, PartialEq, Eq, AsRefStr, EnumString, Display)]
pub enum Status {
    WIP,
    Selected,
    Revision,
    Done,
}
