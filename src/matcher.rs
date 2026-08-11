use crate::options::SearchOptions;

pub fn is_match(line: &str, pattern: &str, opts: &SearchOptions) -> bool {
    if opts.ignore_case {
        line.to_lowercase().contains(&pattern.to_lowercase())
    } else {
        line.contains(pattern)
    }
}
