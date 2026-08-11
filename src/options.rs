pub struct SearchOptions {
    pub ignore_case: bool,
    pub line_numbers: bool,
}

impl SearchOptions {
    pub fn new(ignore_case: bool, line_numbers: bool) -> Self {
        SearchOptions {
            ignore_case,
            line_numbers,
        }
    }
}
