use std::{fs, path::Path};

use crate::error::{io_error, IngestError};

const HEADER_BYTES: usize = 20;
const MAT_TYPE_INT16: i32 = 30;
const MATRIX_NAME: &[u8] = b"val\0";

pub fn read_mat(path: &Path) -> Result<Vec<i16>, IngestError> {
    let bytes = fs::read(path).map_err(|source| io_error(path, source))?;
    parse_mat_bytes(&bytes, path)
}

pub fn parse_mat_bytes(bytes: &[u8], source: &Path) -> Result<Vec<i16>, IngestError> {
    if bytes.len() < HEADER_BYTES {
        return Err(mat_error(source, "faltan bytes de cabecera"));
    }
    let data_type = read_i32(bytes, 0, source)?;
    let rows = read_i32(bytes, 4, source)?;
    let columns = read_i32(bytes, 8, source)?;
    let imaginary = read_i32(bytes, 12, source)?;
    let name_length = read_i32(bytes, 16, source)?;
    if data_type != MAT_TYPE_INT16 {
        return Err(mat_error(
            source,
            &format!("tipo de dato {data_type}; se esperaba {MAT_TYPE_INT16}"),
        ));
    }
    if rows != 1 || columns <= 0 {
        return Err(mat_error(
            source,
            &format!("dimensiones {rows}x{columns}; se esperaba 1xN con N positivo"),
        ));
    }
    if imaginary != 0 {
        return Err(mat_error(source, "la matriz compleja no está soportada"));
    }
    if name_length != MATRIX_NAME.len() as i32 {
        return Err(mat_error(
            source,
            &format!("longitud de nombre {name_length}; se esperaba 4"),
        ));
    }
    let name_start = HEADER_BYTES;
    let name_end = name_start + name_length as usize;
    let name = bytes
        .get(name_start..name_end)
        .ok_or_else(|| mat_error(source, "archivo truncado dentro del nombre de matriz"))?;
    if name != MATRIX_NAME {
        return Err(mat_error(source, "nombre de matriz distinto de val\\0"));
    }
    let count = columns as usize;
    let data_bytes = count
        .checked_mul(2)
        .ok_or_else(|| mat_error(source, "cantidad de muestras fuera de rango"))?;
    let expected_len = name_end
        .checked_add(data_bytes)
        .ok_or_else(|| mat_error(source, "tamaño esperado fuera de rango"))?;
    if bytes.len() != expected_len {
        return Err(mat_error(
            source,
            &format!(
                "tamaño {} bytes; se esperaban {} para {} muestras",
                bytes.len(),
                expected_len,
                count
            ),
        ));
    }
    (0..count)
        .map(|index| read_i16(bytes, name_end + index * 2, source))
        .collect()
}

fn read_i32(bytes: &[u8], offset: usize, source: &Path) -> Result<i32, IngestError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| mat_error(source, "offset de cabecera fuera de rango"))?;
    let raw = bytes
        .get(offset..end)
        .ok_or_else(|| mat_error(source, "archivo truncado en cabecera"))?;
    let array: [u8; 4] = raw
        .try_into()
        .map_err(|_| mat_error(source, "cabecera de 4 bytes inválida"))?;
    Ok(i32::from_le_bytes(array))
}

fn read_i16(bytes: &[u8], offset: usize, source: &Path) -> Result<i16, IngestError> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| mat_error(source, "offset de muestra fuera de rango"))?;
    let raw = bytes
        .get(offset..end)
        .ok_or_else(|| mat_error(source, "archivo truncado en datos"))?;
    let array: [u8; 2] = raw
        .try_into()
        .map_err(|_| mat_error(source, "muestra de 2 bytes inválida"))?;
    Ok(i16::from_le_bytes(array))
}

fn mat_error(path: &Path, message: &str) -> IngestError {
    IngestError::Mat {
        path: path.to_owned(),
        message: message.to_owned(),
    }
}
