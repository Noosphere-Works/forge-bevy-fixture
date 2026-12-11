//! Prints its name and version.

fn main() {
    println!("{}", line());
}

/// What the tool prints.
fn line() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn print_name_and_version() {
        assert_eq!(line(), "tool 0.1.0", "the line names the tool and its version");
    }
}
