use crate::error::{PageSmithError, Result};
use crate::storage::page::read_u32;
use crate::types::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub values: Vec<Value>,
}

pub fn encode_row(row: &Row) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();

    bytes.extend_from_slice(&(row.values.len() as u16).to_le_bytes());

    for value in &row.values {
        match value {
            Value::Null => {
                bytes.push(0);
                bytes.extend_from_slice(&0u32.to_le_bytes());
            }

            Value::Int(value) => {
                bytes.push(1);
                bytes.extend_from_slice(&8u32.to_le_bytes());
                bytes.extend_from_slice(&value.to_le_bytes());
            }

            Value::Text(value) => {
                let raw = value.as_bytes();

                bytes.push(2);
                bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
                bytes.extend_from_slice(raw);
            }

            Value::Bool(value) => {
                bytes.push(3);
                bytes.extend_from_slice(&1u32.to_le_bytes());
                bytes.push(if *value { 1 } else { 0 });
            }
        }
    }

    Ok(bytes)
}

pub fn decode_row(bytes: &[u8]) -> Result<Row> {
    if bytes.len() < 2 {
        return Err(PageSmithError::Storage(
            "row is too short to contain column count".to_string(),
        ));
    }

    let column_count = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let mut offset = 2;
    let mut values = Vec::with_capacity(column_count);

    for _ in 0..column_count {
        if offset + 5 > bytes.len() {
            return Err(PageSmithError::Storage(
                "row ended before value header".to_string(),
            ));
        }

        let value_type = bytes[offset];
        offset += 1;

        let length = read_u32(bytes, offset) as usize;
        offset += 4;

        if offset + length > bytes.len() {
            return Err(PageSmithError::Storage(
                "row value extends past end of row".to_string(),
            ));
        }

        let payload = &bytes[offset..offset + length];
        offset += length;

        let value = match value_type {
            0 => Value::Null,

            1 => {
                if payload.len() != 8 {
                    return Err(PageSmithError::Storage(
                        "invalid INT payload length".to_string(),
                    ));
                }

                let mut raw = [0u8; 8];
                raw.copy_from_slice(payload);

                Value::Int(i64::from_le_bytes(raw))
            }

            2 => {
                let text = String::from_utf8(payload.to_vec()).map_err(|_| {
                    PageSmithError::Storage("invalid UTF-8 text payload".to_string())
                })?;

                Value::Text(text)
            }

            3 => {
                if payload.len() != 1 {
                    return Err(PageSmithError::Storage(
                        "invalid BOOL payload length".to_string(),
                    ));
                }

                Value::Bool(payload[0] != 0)
            }

            other => {
                return Err(PageSmithError::Storage(format!(
                    "unknown value type: {}",
                    other
                )));
            }
        };

        values.push(value);
    }

    Ok(Row { values })
}
