use crate::types::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum ExecutionResult {
    Message(String),
    ResultSet(ResultSet),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}
