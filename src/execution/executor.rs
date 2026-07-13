use crate::catalog::CatalogStore;
use crate::error::Result;
use crate::execution::plan::{FilterPlan, LogicalPlan, ProjectionPlan};
use crate::execution::result::{ExecutionResult, ResultSet};
use crate::storage::heap::HeapFile;
use crate::storage::pager::Pager;
use crate::storage::row::Row;
use crate::types::Value;

pub struct Executor;

impl Executor {
    pub fn execute(
        plan: LogicalPlan,
        catalog: &mut CatalogStore,
        pager: &mut Pager,
    ) -> Result<ExecutionResult> {
        match plan {
            LogicalPlan::CreateTable {
                table_name,
                columns,
            } => {
                catalog.create_table(pager, table_name, columns)?;
                Ok(ExecutionResult::Message("ok".to_string()))
            }

            LogicalPlan::Insert { table, values } => {
                let mut heap = HeapFile::new(pager, table.root_page_id);
                heap.insert_row(Row { values })?;

                Ok(ExecutionResult::Message("inserted 1 row".to_string()))
            }

            LogicalPlan::Select {
                table,
                projection,
                filter,
            } => {
                let mut heap = HeapFile::new(pager, table.root_page_id);
                let rows = heap.scan_rows()?;

                let mut result_rows = Vec::new();

                for row in rows {
                    if passes_filter(&row.values, filter.as_ref()) {
                        result_rows.push(project_row(&row.values, &projection));
                    }
                }

                let columns = match projection {
                    ProjectionPlan::All => table
                        .columns
                        .iter()
                        .map(|column| column.name.clone())
                        .collect(),

                    ProjectionPlan::Columns(indexes) => indexes
                        .iter()
                        .map(|index| table.columns[*index].name.clone())
                        .collect(),
                };

                Ok(ExecutionResult::ResultSet(ResultSet {
                    columns,
                    rows: result_rows,
                }))
            }
        }
    }
}

fn passes_filter(values: &[Value], filter: Option<&FilterPlan>) -> bool {
    match filter {
        None => true,
        Some(filter) => values
            .get(filter.column_index)
            .map(|value| value == &filter.value)
            .unwrap_or(false),
    }
}

fn project_row(values: &[Value], projection: &ProjectionPlan) -> Vec<Value> {
    match projection {
        ProjectionPlan::All => values.to_vec(),

        ProjectionPlan::Columns(indexes) => {
            indexes.iter().map(|index| values[*index].clone()).collect()
        }
    }
}
