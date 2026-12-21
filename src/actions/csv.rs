/// Parser CSV sederhana: BOM, pemisah koma atau titik koma, kolom berkutip
/// dengan koma/baris baru di dalamnya, dan escape "" untuk kutip.
pub struct ParsedCsv {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn split_csv(text: &str, delimiter: char) -> Vec<Vec<String>> {
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = source.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(ch);
            }
            continue;
        }

        if ch == '"' {
            in_quotes = true;
        } else if ch == delimiter {
            row.push(std::mem::take(&mut cell));
        } else if ch == '\n' {
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
        } else if ch != '\r' {
            cell.push(ch);
        }
    }

    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }

    rows
}

pub fn parse_csv(text: &str) -> ParsedCsv {
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    let first_line = source.lines().next().unwrap_or("");
    let delimiter = if first_line.contains(';') && !first_line.contains(',') {
        ';'
    } else {
        ','
    };

    let raw_rows: Vec<Vec<String>> = split_csv(text, delimiter)
        .into_iter()
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .collect();

    if raw_rows.is_empty() {
        return ParsedCsv {
            headers: Vec::new(),
            rows: Vec::new(),
        };
    }

    let headers = raw_rows[0]
        .iter()
        .map(|header| header.trim().to_lowercase())
        .collect();

    let rows = raw_rows[1..]
        .iter()
        .map(|row| row.iter().map(|cell| cell.trim().to_owned()).collect())
        .collect();

    ParsedCsv { headers, rows }
}

/// Satu sel CSV untuk ekspor: teks berawalan = + - @ diberi awalan ' agar aman
/// di Excel/Sheets. Angka dibiarkan apa adanya.
pub fn csv_cell(value: &str, is_number: bool) -> String {
    let trimmed = value.trim_start_matches(['\t', '\r', '\n', ' ']);
    let safe = if !is_number && trimmed.starts_with(['=', '+', '-', '@']) {
        format!("'{value}")
    } else {
        value.to_owned()
    };

    format!("\"{}\"", safe.replace('"', "\"\""))
}
