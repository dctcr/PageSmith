use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::error::{PageSmithError, Result};
use crate::storage::page::{
    read_u16, write_u16, write_u32, Page, PageType, CATALOG_ROOT_PAGE_ID, HEADER_PAGE_ID, PAGE_SIZE,
};

const MAGIC: &[u8; 8] = b"PGSMITH\0";

pub struct Pager {
    file: File,
    page_count: u32,
}

impl Pager {
    pub fn open(path: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        let metadata = file.metadata()?;

        if metadata.len() == 0 {
            let mut pager = Self {
                file,
                page_count: 0,
            };

            pager.initialize_file()?;
            return Ok(pager);
        }

        let page_count = (metadata.len() as usize / PAGE_SIZE) as u32;

        let mut pager = Self { file, page_count };
        pager.validate_header()?;

        Ok(pager)
    }

    pub fn read_page(&mut self, page_id: u32) -> Result<Page> {
        if page_id >= self.page_count {
            return Err(PageSmithError::Storage(format!(
                "page {} out of bounds",
                page_id
            )));
        }

        let mut data = [0u8; PAGE_SIZE];

        self.file.seek(SeekFrom::Start(page_offset(page_id)))?;
        self.file.read_exact(&mut data)?;

        Ok(Page { id: page_id, data })
    }

    pub fn write_page(&mut self, page: &Page) -> Result<()> {
        self.file.seek(SeekFrom::Start(page_offset(page.id)))?;
        self.file.write_all(&page.data)?;
        self.file.flush()?;

        Ok(())
    }

    pub fn allocate_page(&mut self, page_type: PageType) -> Result<Page> {
        let page_id = self.page_count;
        let page = Page::new(page_id, page_type);

        self.page_count += 1;
        self.write_page(&page)?;
        self.update_header_page_count()?;

        Ok(page)
    }

    pub fn page_count(&self) -> u32 {
        self.page_count
    }

    pub fn initialize_file(&mut self) -> Result<()> {
        let mut header = Page::new(HEADER_PAGE_ID, PageType::Header);

        header.data[0..8].copy_from_slice(MAGIC);
        write_u16(&mut header.data, 8, 1);
        write_u16(&mut header.data, 10, PAGE_SIZE as u16);
        write_u32(&mut header.data, 12, 2);
        write_u32(&mut header.data, 16, CATALOG_ROOT_PAGE_ID);

        let catalog = Page::new(CATALOG_ROOT_PAGE_ID, PageType::Catalog);

        self.page_count = 2;
        self.write_page(&header)?;
        self.write_page(&catalog)?;

        Ok(())
    }

    fn validate_header(&mut self) -> Result<()> {
        let header = self.read_page(HEADER_PAGE_ID)?;

        if &header.data[0..8] != MAGIC {
            return Err(PageSmithError::Storage(
                "invalid PageSmith database file".to_string(),
            ));
        }

        let page_size = read_u16(&header.data, 10) as usize;

        if page_size != PAGE_SIZE {
            return Err(PageSmithError::Storage(format!(
                "unsupported page size: {}",
                page_size
            )));
        }

        Ok(())
    }

    fn update_header_page_count(&mut self) -> Result<()> {
        let mut header = self.read_page(HEADER_PAGE_ID)?;
        write_u32(&mut header.data, 12, self.page_count);
        self.write_page(&header)
    }
}

fn page_offset(page_id: u32) -> u64 {
    page_id as u64 * PAGE_SIZE as u64
}
