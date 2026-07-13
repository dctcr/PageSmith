use crate::types::DataType;

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    pub ordinal: usize,
    pub nullable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableSchema {
    pub table_id: u32,
    pub name: String,
    pub columns: Vec<Column>,
    pub root_page_id: u32,
}

impl TableSchema {
    pub fn column_index(&self, column_name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.name == column_name)
    }

    pub fn to_create_statement(&self) -> String {
        let columns = self
            .columns
            .iter()
            .map(|column| format!("{} ({});", column.name, column.data_type))
            .collect::<Vec<_>>()
            .join(", ");

        format!("CREATE TABLE {} ({});", self.name, columns)
    }
}
