use std::path::Path;

use crate::catalog::{CatalogStore, TableSchema};
use crate::error::Result;
use crate::execution::executor::Executor;
use crate::execution::planner::Planner;
use crate::execution::result::ExecutionResult;
use crate::sql::parse_statement;
use crate::storage::pager::Pager;

pub struct Engine {
    catalog: CatalogStore,
    pager: Pager,
}

impl Engine {
    pub fn open(path: &Path) -> Result<Self> {
        let mut pager = Pager::open(path)?;
        let catalog = CatalogStore::load(&mut pager)?;

        Ok(Self { catalog, pager })
    }

    pub fn execute(&mut self, sql: &str) -> Result<ExecutionResult> {
        let statement = parse_statement(sql)?;
        let plan = Planner::plan(statement, &self.catalog)?;
        Executor::execute(plan, &mut self.catalog, &mut self.pager)
    }

    pub fn list_tables(&self) -> Vec<TableSchema> {
        self.catalog.list_tables()
    }
}
