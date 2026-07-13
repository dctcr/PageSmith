use crate::error::{PageSmithError, Result};
use crate::storage::page::PageType;
use crate::storage::pager::Pager;
use crate::storage::row::{decode_row, encode_row, Row};

pub struct HeapFile<'a> {
    pager: &'a mut Pager,
    root_page_id: u32,
}

impl<'a> HeapFile<'a> {
    pub fn new(pager: &'a mut Pager, root_page_id: u32) -> Self {
        Self {
            pager,
            root_page_id,
        }
    }

    pub fn insert_row(&mut self, row: Row) -> Result<()> {
        let encoded = encode_row(&row)?;
        let current_page_id = self.root_page_id;

        loop {
            let mut page = self.pager.read_page(current_page_id)?;

            if page.page_type()? != PageType::TableHeap {
                return Err(PageSmithError::Storage(format!(
                    "page {} is not a table heap page",
                    current_page_id,
                )));
            }

            match page.insert_cell(&encoded) {
                Ok(()) => {
                    self.pager.write_page(&page)?;
                    return Ok(());
                }

                Err(_) => {
                    let mut new_page = self.pager.allocate_page(PageType::TableHeap)?;

                    page.set_next_page_id(new_page.id);
                    self.pager.write_page(&page)?;

                    new_page.insert_cell(&encoded)?;
                    self.pager.write_page(&new_page)?;

                    return Ok(());
                }
            }
        }
    }

    pub fn scan_rows(&mut self) -> Result<Vec<Row>> {
        let mut rows = Vec::new();
        let mut current_page_id = self.root_page_id;

        loop {
            let page = self.pager.read_page(current_page_id)?;

            if page.page_type()? != PageType::TableHeap {
                return Err(PageSmithError::Storage(format!(
                    "page {} is not a table heap page",
                    current_page_id
                )));
            }

            for cell in page.cells() {
                rows.push(decode_row(cell)?);
            }

            if page.next_page_id() == 0 {
                break;
            }

            current_page_id = page.next_page_id();
        }

        Ok(rows)
    }
}
