use crate::TrainError;

pub(crate) fn parse_csv(text: &str) -> Result<Vec<Vec<String>>, TrainError> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match (ch, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => {
                row.push(field.trim().to_owned());
                field.clear();
            }
            ('\n', false) => {
                row.push(field.trim().to_owned());
                field.clear();
                if !row.iter().all(String::is_empty) {
                    rows.push(std::mem::take(&mut row));
                }
            }
            ('\r', false) => {}
            _ => field.push(ch),
        }
    }
    if quoted {
        return Err(TrainError::Csv("comillas sin cerrar".into()));
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_owned());
        rows.push(row);
    }
    Ok(rows)
}
