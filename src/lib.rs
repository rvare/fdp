/*
Copyright 2026 Richard Varela (rvare) <richardvare13@gmail.com>
This file is part of fdp, which is released under GPL v3.

fdp is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License as published by the Free Software Foundation,
either version 3 of the License, or (at your option) any later version.

fdp is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with fdp.
If not, see <https://www.gnu.org/licenses/>.
*/

pub fn convert_to_backward_slash(dp_str: String) -> String {
    dp_str.replace("/", "\\")
}

pub fn convert_to_forward_slash(dp_str: String) -> String {
    dp_str.replace("\\", "/")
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

pub fn convert_to_escaped_slash(dp_str: String) -> String {
    dp_str.replace("\\", "\\\\").replace("/", "\\\\")
}

pub fn remove_drive_letter(dp_str: String) -> String {
    dp_str.chars().skip(2).collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn test_backward_slash_conversion() {
        let test_var1: String = String::from("foo/bar/go");
        let test_out1: String = convert_to_backward_slash(test_var1);
        assert_eq!(test_out1, "foo\\bar\\go");

        let test_var2: String = String::from("/c/Users/user/Rust/Programming/fdp");
        let test_out2: String = convert_to_backward_slash(test_var2);
        assert_eq!(test_out2, "\\c\\Users\\user\\Rust\\Programming\\fdp");
    }

    #[test]
    fn test_forward_slash_conversion() {
        let test_var1: String = String::from("foo\\bar\\go");
        let test_out1: String = convert_to_forward_slash(test_var1);
        assert_eq!(test_out1, "foo/bar/go");

        let test_var2: String = String::from("\\c\\Users\\user\\Rust\\Programming\\fdp");
        let test_out2: String = convert_to_forward_slash(test_var2);
        assert_eq!(test_out2, "/c/Users/user/Rust/Programming/fdp");
    }

    #[test]
    fn test_escaped_slash_conversion() {
        let test_var1: String = String::from("foo/bar/go");
        let test_out1: String = convert_to_escaped_slash(test_var1);
        assert_eq!(test_out1, "foo\\\\bar\\\\go");

        let test_var2: String = String::from("foo\\bar\\go");
        let test_out2: String = convert_to_escaped_slash(test_var2);
        assert_eq!(test_out2, "foo\\\\bar\\\\go");

        let test_var3: String = String::from("foo\\bar/go");
        let test_out3: String = convert_to_escaped_slash(test_var3);
        assert_eq!(test_out3, "foo\\\\bar\\\\go");
    }

    #[test]
    fn test_remove_drive_letter() {
        let result = remove_drive_letter(String::from("C:\\foo\\bar"));
        assert_eq!(result, "\\foo\\bar");
    }
}
