/// `rows` as text with each column padded to its widest cell and two spaces
/// between columns, as `column -t` prints them.
pub fn columns(rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = Vec::new();

    for row in rows {
        for (index, cell) in row.iter().enumerate() {
            if index == widths.len() {
                widths.push(0);
            }

            widths[index] = widths[index].max(cell.chars().count());
        }
    }

    let mut text = String::new();

    for row in rows {
        let mut line = String::new();

        for (index, cell) in row.iter().enumerate() {
            if index + 1 == row.len() {
                line.push_str(cell);
            } else {
                line.push_str(&format!("{cell:<width$}  ", width = widths[index]));
            }
        }

        text.push_str(&line);
        text.push('\n');
    }

    text
}

#[cfg(test)]
mod tests {
    use crate::columns;

    #[test]
    fn pads_each_column_to_its_widest_cell() {
        let rows = vec![
            vec!["vxl".to_string(), "0.9.1".to_string(), "0.10.0".to_string()],
            vec![
                "voxsmith".to_string(),
                "0.8.2".to_string(),
                "0.8.3".to_string(),
            ],
        ];

        assert_eq!(
            columns(&rows),
            "vxl       0.9.1  0.10.0\nvoxsmith  0.8.2  0.8.3\n"
        );
    }
}
