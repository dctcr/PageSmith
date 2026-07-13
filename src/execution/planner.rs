use crate::catalog::schema::Column;
use crate::catalog::CatalogStore;
use crate::error::{PageSmithError, Result};
use crate::execution::plan::{FilterPlan, LogicalPlan, ProjectionPlan};
use crate::sql::ast::*;
use crate::types::{DataType, Value};

pub struct Planner;

impl Planner {
    pub fn plan(statement: Statement, catalog: &CatalogStore) -> Result<LogicalPlan> {
        match statement {
            Statement::CreateTable(stmt) => Self::plan_create_table(stmt),
            Statement::Insert(stmt) => Self::plan_insert(stmt, catalog),
            Statement::Select(stmt) => Self::plan_select(stmt, catalog),
        }
    }

    fn plan_create_table(stmt: CreateTableStatement) -> Result<LogicalPlan> {
        let columns = stmt
            .columns
            .into_iter()
            .enumerate()
            .map(|(index, column)| Column {
                name: column.name,
                data_type: column.data_type,
                ordinal: index,
                nullable: false,
            })
            .collect();

        Ok(LogicalPlan::CreateTable {
            table_name: stmt.table_name,
            columns,
        })
    }

    fn plan_insert(stmt: InsertStatement, catalog: &CatalogStore) -> Result<LogicalPlan> {
        let table = catalog.get_table(&stmt.table_name)?;

        if stmt.values.len() != table.columns.len() {
            return Err(PageSmithError::Planning(format!(
                "expected {} values, got {}",
                table.columns.len(),
                stmt.values.len()
            )));
        }

        let values = stmt
            .values
            .into_iter()
            .enumerate()
            .map(|(index, literal)| {
                let column = &table.columns[index];
                let value = Self::literal_to_value(literal);

                Self::ensure_type_matches(&column.name, &column.data_type, &value)?;

                Ok(value)
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(LogicalPlan::Insert { table, values })
    }

    fn plan_select(stmt: SelectStatement, catalog: &CatalogStore) -> Result<LogicalPlan> {
        let table = catalog.get_table(&stmt.table_name)?;

        let projection = match stmt.projection {
            Projection::All => ProjectionPlan::All,

            Projection::Columns(names) => {
                let indexes = names
                    .into_iter()
                    .map(|name| {
                        table
                            .column_index(&name)
                            .ok_or_else(|| PageSmithError::UnknownColumn(name))
                    })
                    .collect::<Result<Vec<_>>>()?;

                ProjectionPlan::Columns(indexes)
            }
        };

        let filter = match stmt.filter {
            Some(where_clause) => {
                let column_index = table
                    .column_index(&where_clause.column)
                    .ok_or_else(|| PageSmithError::UnknownColumn(where_clause.column.clone()))?;

                let column = &table.columns[column_index];
                let value = Self::literal_to_value(where_clause.value);

                Self::ensure_type_matches(&column.name, &column.data_type, &value)?;

                Some(FilterPlan {
                    column_index,
                    op: where_clause.op,
                    value,
                })
            }

            None => None,
        };

        Ok(LogicalPlan::Select {
            table,
            projection,
            filter,
        })
    }

    fn literal_to_value(literal: Literal) -> Value {
        match literal {
            Literal::Int(value) => Value::Int(value),
            Literal::Text(value) => Value::Text(value),
            Literal::Bool(value) => Value::Bool(value),
        }
    }

    fn ensure_type_matches(column: &str, expected: &DataType, value: &Value) -> Result<()> {
        let matches = matches!(
            (expected, value),
            (DataType::Int, Value::Int(_))
                | (DataType::Text, Value::Text(_))
                | (DataType::Bool, Value::Bool(_))
        );

        if matches {
            Ok(())
        } else {
            Err(PageSmithError::TypeMismatch {
                column: column.to_string(),
                expected: expected.to_string(),
                actual: value.data_type_name().to_string(),
            })
        }
    }
}
