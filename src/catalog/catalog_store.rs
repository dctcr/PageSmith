use std::collections::{HashMap, HashSet};

use crate::catalog::schema::{Column, TableSchema};
use crate::error::{PageSmithError, Result};
use crate::storage::page::{Page, PageType, CATALOG_ROOT_PAGE_ID};
use crate::storage::pager::Pager;
use crate::types::DataType;

pub struct CatalogStore {
    tables_by_name: HashMap<String, TableSchema>,
    next_table_id: u32,
}

impl CatalogStore {
    pub fn load(pager: &mut Pager) -> Result<Self> {
        let catalog_page = pager.read_page(CATALOG_ROOT_PAGE_ID)?;

        if catalog_page.page_type()? != PageType::Catalog {
            return Err(PageSmithError::Catalog(
                "catalog root page is not a catalog page".to_string(),
            ));
        }

        let mut tables_by_name = HashMap::new();
        let mut max_table_id = 0;

        for cell in catalog_page.cells() {
            let schema = decode_catalog_record(cell)?;

            max_table_id = max_table_id.max(schema.table_id);

            if tables_by_name.contains_key(&schema.name) {
                return Err(PageSmithError::Catalog(format!(
                    "duplicate table '{}' found in catalog",
                    schema.name
                )));
            }

            tables_by_name.insert(schema.name.clone(), schema);
        }

        Ok(Self {
            tables_by_name,
            next_table_id: max_table_id + 1,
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

        let root_page = pager.allocate_page(PageType::TableHeap)?;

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

    pub fn persist(&self, pager: &mut Pager) -> Result<()> {
        let mut catalog_page = Page::new(CATALOG_ROOT_PAGE_ID, PageType::Catalog);

        let mut tables = self.list_tables();

        tables.sort_by_key(|table| table.table_id);

        for table in tables {
            let record = encode_catalog_record(&table)?;

            catalog_page.insert_cell(&record).map_err(|_| {
                PageSmithError::Catalog(
                    "catalog is too large for single-page MVP catalog storage".to_string(),
                )
            })?;
        }

        pager.write_page(&catalog_page)?;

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

fn encode_catalog_record(schema: &TableSchema) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();

    bytes.extend_from_slice(&schema.table_id.to_le_bytes());
    bytes.extend_from_slice(&schema.root_page_id.to_le_bytes());

    write_string(&mut bytes, &schema.name)?;

    bytes.extend_from_slice(&(schema.columns.len() as u16).to_le_bytes());

    for column in &schema.columns {
        write_string(&mut bytes, &column.name)?;

        bytes.push(match column.data_type {
            DataType::Int => 1,
            DataType::Text => 2,
            DataType::Bool => 3,
        });

        bytes.push(if column.nullable { 1 } else { 0 });
    }

    Ok(bytes)
}

fn decode_catalog_record(bytes: &[u8]) -> Result<TableSchema> {
    let mut cursor = Cursor::new(bytes);

    let table_id = cursor.read_u32()?;
    let root_page_id = cursor.read_u32()?;
    let name = cursor.read_string()?;

    let column_count = cursor.read_u16()? as usize;
    let mut columns = Vec::with_capacity(column_count);

    for ordinal in 0..column_count {
        let column_name = cursor.read_string()?;

        let data_type = match cursor.read_u8()? {
            1 => DataType::Int,
            2 => DataType::Text,
            3 => DataType::Bool,
            other => {
                return Err(PageSmithError::Catalog(format!(
                    "unknown catalog column type: {}",
                    other
                )));
            }
        };

        let nullable = match cursor.read_u8()? {
            0 => false,
            1 => true,
            other => {
                return Err(PageSmithError::Catalog(format!(
                    "invalid nullable flag in catalog: {}",
                    other
                )));
            }
        };

        columns.push(Column {
            name: column_name,
            data_type,
            ordinal,
            nullable,
        });
    }

    Ok(TableSchema {
        table_id,
        name,
        columns,
        root_page_id,
    })
}

fn write_string(bytes: &mut Vec<u8>, value: &str) -> Result<()> {
    let raw = value.as_bytes();

    if raw.len() > u16::MAX as usize {
        return Err(PageSmithError::Catalog(format!(
            "string too long for catalog record: {}",
            value
        )));
    }

    bytes.extend_from_slice(&(raw.len() as u16).to_le_bytes());
    bytes.extend_from_slice(raw);

    Ok(())
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn read_u8(&mut self) -> Result<u8> {
        if self.offset + 1 > self.bytes.len() {
            return Err(PageSmithError::Catalog(
                "catalog record ended unexpectedly while reading u8".to_string(),
            ));
        }

        let value = self.bytes[self.offset];
        self.offset += 1;

        Ok(value)
    }

    fn read_u16(&mut self) -> Result<u16> {
        if self.offset + 2 > self.bytes.len() {
            return Err(PageSmithError::Catalog(
                "catalog record ended unexpectedly while reading u16".to_string(),
            ));
        }

        let value = u16::from_le_bytes([self.bytes[self.offset], self.bytes[self.offset + 1]]);

        self.offset += 2;

        Ok(value)
    }

    fn read_u32(&mut self) -> Result<u32> {
        if self.offset + 4 > self.bytes.len() {
            return Err(PageSmithError::Catalog(
                "catalog record ended unexpectedly while reading u32".to_string(),
            ));
        }

        let value = u32::from_le_bytes([
            self.bytes[self.offset],
            self.bytes[self.offset + 1],
            self.bytes[self.offset + 2],
            self.bytes[self.offset + 3],
        ]);

        self.offset += 4;

        Ok(value)
    }

    fn read_string(&mut self) -> Result<String> {
        let length = self.read_u16()? as usize;

        if self.offset + length > self.bytes.len() {
            return Err(PageSmithError::Catalog(
                "catalog record ended unexpectedly while reading string".to_string(),
            ));
        }

        let raw = &self.bytes[self.offset..self.offset + length];
        self.offset += length;

        String::from_utf8(raw.to_vec()).map_err(|_| {
            PageSmithError::Catalog("catalog contained invalid UTF-8 string".to_string())
        })
    }
}
