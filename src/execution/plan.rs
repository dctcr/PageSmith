use crate::catalog::schema::{Column, TableSchema};
use crate::sql::ast::ComparisonOp;
use crate::types::Value;

#[derive(Debug, Clone)]
pub enum LogicalPlan {
    CreateTable {
        table_name: String,
        columns: Vec<Column>,
    },

    Insert {
        table: TableSchema,
        values: Vec<Value>,
    },

    Select {
        table: TableSchema,
        projection: ProjectionPlan,
        filter: Option<FilterPlan>,
    },
}

#[derive(Debug, Clone)]
pub enum ProjectionPlan {
    All,
    Columns(Vec<usize>),
}

#[derive(Debug, Clone)]
pub struct FilterPlan {
    pub column_index: usize,
    pub op: ComparisonOp,
    pub value: Value,
}
