use crate::error::{PageSmithError, Result};

pub const PAGE_SIZE: usize = 4096;
pub const PAGE_HEADER_SIZE: usize = 16;
pub const CELL_POINTER_SIZE: usize = 4;

pub const HEADER_PAGE_ID: u32 = 0;
pub const CATALOG_ROOT_PAGE_ID: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PageType {
    Header = 1,
    Catalog = 2,
    TableHeap = 3,
}

impl TryFrom<u8> for PageType {
    type Error = PageSmithError;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            1 => Ok(Self::Header),
            2 => Ok(Self::Catalog),
            3 => Ok(Self::TableHeap),
            _ => Err(PageSmithError::Storage(format!(
                "unknown page type: {}",
                value
            ))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Page {
    pub id: u32,
    pub data: [u8; PAGE_SIZE],
}

impl Page {
    pub fn new(id: u32, page_type: PageType) -> Self {
        let mut data = [0u8; PAGE_SIZE];

        data[0] = page_type as u8;
        write_u16(&mut data, 1, 0);
        write_u16(&mut data, 3, PAGE_SIZE as u16);
        write_u32(&mut data, 5, 0);

        Self { id, data }
    }

    pub fn page_type(&self) -> Result<PageType> {
        PageType::try_from(self.data[0])
    }

    pub fn cell_count(&self) -> u16 {
        read_u16(&self.data, 1)
    }

    pub fn free_space_offset(&self) -> u16 {
        read_u16(&self.data, 3)
    }

    pub fn next_page_id(&self) -> u32 {
        read_u32(&self.data, 5)
    }

    pub fn set_next_page_id(&mut self, page_id: u32) {
        write_u32(&mut self.data, 5, page_id);
    }

    pub fn insert_cell(&mut self, bytes: &[u8]) -> Result<()> {
        let cell_count = self.cell_count() as usize;
        let free_space_offset = self.free_space_offset() as usize;

        let pointer_offset = PAGE_HEADER_SIZE + cell_count * CELL_POINTER_SIZE;
        let required_space = CELL_POINTER_SIZE + bytes.len();

        if free_space_offset < pointer_offset + required_space {
            return Err(PageSmithError::Storage("page is full".to_string()));
        }

        let cell_offset = free_space_offset - bytes.len();

        self.data[cell_offset..cell_offset + bytes.len()].copy_from_slice(bytes);

        write_u16(&mut self.data, pointer_offset, cell_offset as u16);
        write_u16(&mut self.data, pointer_offset + 2, bytes.len() as u16);

        write_u16(&mut self.data, 1, (cell_count + 1) as u16);
        write_u16(&mut self.data, 3, cell_offset as u16);

        Ok(())
    }

    pub fn cells(&self) -> Vec<&[u8]> {
        let mut cells = Vec::new();

        for index in 0..self.cell_count() as usize {
            let pointer_offset = PAGE_HEADER_SIZE + index * CELL_POINTER_SIZE;

            let cell_offset = read_u16(&self.data, pointer_offset) as usize;
            let cell_length = read_u16(&self.data, pointer_offset + 2) as usize;

            cells.push(&self.data[cell_offset..cell_offset + cell_length]);
        }

        cells
    }
}

pub fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

pub fn write_u16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

pub fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

pub fn write_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}
