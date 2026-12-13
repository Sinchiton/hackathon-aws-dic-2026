use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum LabError {
    #[error("la tabla está vacía")]
    EmptyTable,
    #[error("la tabla excede el límite de {0} filas")]
    TooManyRows(usize),
    #[error("fila {row}: falta {field}")]
    MissingField { row: usize, field: &'static str },
    #[error("fila {row}: {field} contiene caracteres de control")]
    ControlCharacter { row: usize, field: &'static str },
    #[error("fila {row}: id duplicado `{id}`")]
    DuplicateId { row: usize, id: String },
    #[error("fila {row}: valor no finito")]
    NonFiniteValue { row: usize },
    #[error("fila {row}: valor fuera del límite de ingeniería")]
    ValueOutOfBounds { row: usize },
    #[error("fila {row}: unidad desconocida `{unit}`")]
    UnknownUnit { row: usize, unit: String },
    #[error("fila {row}: rango de referencia inválido `{range}`")]
    InvalidReferenceRange { row: usize, range: String },
    #[error("fila {row}: el rango no contiene números finitos")]
    NonFiniteReferenceRange { row: usize },
    #[error("fila {row}: el rango tiene límite inferior mayor que el superior")]
    ReversedReferenceRange { row: usize },
    #[error("índice de fila fuera de rango: {row}")]
    RowOutOfBounds { row: usize },
}
