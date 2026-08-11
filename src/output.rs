use crate::options::SearchOptions;

pub fn format_line(line_num: usize, line: &str, opts: &SearchOptions) -> String {
    if opts.line_numbers {
        format!("{}: {}", line_num, line)
    } else {
        line.to_string()
    }
}
