pub fn convert_to_backward_slash(dp_str: String) -> String {
    dp_str
        .chars()
        .map(|c| match c {
            '/' => '\\',
            _ => c,
        })
        .collect()
}

pub fn convert_to_forward_slash(dp_str: String) -> String {
    dp_str
        .chars()
        .map(|c| match c {
            '\\' => '/',
            _ => c,
        })
        .collect()
}

pub fn reverse_slashes(dp_str: String) -> String {
    dp_str
        .chars()
        .map(|c| match c {
            '/' => '\\',
            '\\' => '/',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn test_backward_slash_conversion() {
        let test_var1: &str = "foo/bar/go";
        let test_out1: String = convert_to_backward_slash(test_var1);
        assert_eq!(test_out1, "foo\\bar\\go");

        let test_var2: &str = "/c/Users/user/Rust/Programming/fdp";
        let test_out2: String = convert_to_backward_slash(test_var2);
        assert_eq!(test_out2, "\\c\\Users\\user\\Rust\\Programming\\fdp");
    }

    #[test]
    fn test_forward_slash_conversion() {
        let test_var1: &str = "foo\\bar\\go";
        let test_out1: String = convert_to_forward_slash(test_var1);
        assert_eq!(test_out1, "foo/bar/go");

        let test_var2: &str = "\\c\\Users\\user\\Rust\\Programming\\fdp";
        let test_out2: String = convert_to_forward_slash(test_var2);
        assert_eq!(test_out2, "/c/Users/user/Rust/Programming/fdp");
    }
}
