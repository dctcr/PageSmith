use crate::execution::result::{ExecutionResult, ResultSet};
use crate::types::Value;

pub fn print_execution_result(result: &ExecutionResult) {
    match result {
        ExecutionResult::Message(message) => println!("{}", message),
        ExecutionResult::ResultSet(result_set) => print_result_set(result_set),
    }
}

fn print_result_set(result_set: &ResultSet) {
    if result_set.columns.is_empty() {
        println!("ok");
        return;
    }

    let widths = compute_widths(result_set);

    print_separator(&widths);
    print_row(&result_set.columns, &widths);
    print_separator(&widths);

    for row in &result_set.rows {
        let display_row: Vec<String> = row.iter().map(value_to_string).collect();
        print_row(&display_row, &widths);
    }

    print_separator(&widths);

    let count = result_set.rows.len();
    let suffix = if count == 1 { "row" } else { "rows" };
    println!("{} {}", count, suffix);
}

fn compute_widths(result_set: &ResultSet) -> Vec<usize> {
    let mut widths: Vec<usize> = result_set.columns.iter().map(|col| col.len()).collect();

    for row in &result_set.rows {
        for (index, value) in row.iter().enumerate() {
            widths[index] = widths[index].max(value_to_string(value).len());
        }
    }

    widths
}

fn value_to_string(value: &Value) -> String {
    value.to_string()
}

fn print_separator(widths: &[usize]) {
    print!("+");
    for width in widths {
        print!("{}+", "-".repeat(width + 2));
    }
    println!();
}

fn print_row(values: &[String], widths: &[usize]) {
    print!("|");
    for (value, width) in values.iter().zip(widths) {
        print!(" {:width$} |", value, width = width);
    }

    println!();
}
