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
        let line = line();
        let (name, version) = line
            .split_once(' ')
            .expect("the line is a name and a version");

        assert_eq!(name, "tool", "the line names the tool");
        assert!(
            version.split('.').count() == 3 &&
                version.split('.').all(|part| part.parse::<u32>().is_ok()),
            "the line's version {version} is X.Y.Z"
        );
    }
}
