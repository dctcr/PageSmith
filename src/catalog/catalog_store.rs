use std::collections::{HashMap, HashSet};

use crate::catalog::schema::{Column, TableSchema};
use crate::error::{PageSmithError, Result};
use crate::storage::pager::Pager;

pub struct CatalogStore {
    tables_by_name: HashMap<String, TableSchema>,
    next_table_id: u32,
}

impl CatalogStore {
    pub fn load(_pager: &mut Pager) -> Result<Self> {
        // Placeholder:
        // 1. Read catalog page chain.
        // 2. Decode catalog records.
        // 3. Build tables_by_name.
        // 4. Compute next_table_id.
        Ok(Self {
            tables_by_name: HashMap::new(),
            next_table_id: 1,
        })
    }

    pub fn create_table(
        &mut self,
        pager: &mut Pager,
        name: String,
        mut columns: Vec<Column>,
    ) -> Result<TableSchema> {
        if self.tables_by_name.contains_key(&name) {
            return Err(PageSmithError::DuplicateTable(name));
        }

        Self::validate_unique_columns(&columns)?;

        for (index, column) in columns.iter_mut().enumerate() {
            column.ordinal = index;
        }

        let root_page = pager.allocate_page(crate::storage::page::PageType::TableHeap)?;

        let schema = TableSchema {
            table_id: self.next_table_id,
            name: name.clone(),
            columns,
            root_page_id: root_page.id,
        };

        self.next_table_id += 1;
        self.tables_by_name.insert(name, schema.clone());

        self.persist(pager)?;

        Ok(schema)
    }

    pub fn get_table(&self, name: &str) -> Result<TableSchema> {
        self.tables_by_name
            .get(name)
            .cloned()
            .ok_or_else(|| PageSmithError::UnknownTable(name.to_string()))
    }

    pub fn list_tables(&self) -> Vec<TableSchema> {
        let mut tables = self.tables_by_name.values().cloned().collect::<Vec<_>>();

        tables.sort_by(|a, b| a.name.cmp(&b.name));
        tables
    }

    pub fn persist(&self, _pager: &mut Pager) -> Result<()> {
        // Placeholder:
        // 1. Encode all table schemas.
        // 2. Rewrite catalog page chain.
        // 3. Flush catalog pages.
        Ok(())
    }

    fn validate_unique_columns(columns: &[Column]) -> Result<()> {
        let mut seen = HashSet::new();

        for column in columns {
            if !seen.insert(column.name.clone()) {
                return Err(PageSmithError::DuplicateColumn(column.name.clone()));
            }
        }

        Ok(())
    }
}
