//! Checked fixture parsing for the validation report.

use core::str::FromStr;

pub(super) struct Row {
    pub(super) args: Vec<&'static str>,
    pub(super) error: &'static str,
    pub(super) value: &'static str,
    pub(super) scale: &'static str,
}

pub(super) fn rows(function: &str) -> Result<Vec<Row>, String> {
    let text = include_str!("../../tests/fixtures/values.tsv");
    let mut found = Vec::new();
    for line in text.lines().skip(2) {
        let columns: Vec<&str> = line.split('\t').collect();
        let [name, args, error, value, scale] = columns.as_slice() else {
            return Err("fixture row must have five columns".to_string());
        };
        if *name == function {
            let row = Row {
                args: args.split(';').collect(),
                error,
                value,
                scale,
            };
            if row.args.is_empty()
                || (!row.error.is_empty() && !row.value.is_empty())
                || row.scale.contains(';')
            {
                return Err(format!("invalid fixture row for {function}"));
            }
            found.push(row);
        }
    }
    if found.is_empty() {
        return Err(format!("no fixture rows for {function}"));
    }
    Ok(found)
}

pub(super) fn list<T: FromStr>(text: &str) -> Result<Vec<T>, String> {
    text.split(',')
        .filter(|item| !item.is_empty())
        .map(|item| item.parse().map_err(|_| format!("not a number: {item}")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{list, rows};

    #[test]
    fn invalid_numbers_are_reported() {
        assert_eq!(
            list::<f64>("1,invalid,2").unwrap_err(),
            "not a number: invalid"
        );
    }

    #[test]
    fn empty_items_keep_the_fixture_reader_rule() {
        assert_eq!(
            list::<f64>("1,,2,").unwrap(),
            vec![f64::from(1), f64::from(2)]
        );
        assert!(list::<f64>("").unwrap().is_empty());
    }

    #[test]
    fn a_missing_function_is_reported() {
        assert!(rows("no_such_function").is_err());
    }
}
