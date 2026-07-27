#![allow(unused)]

use std::path::PathBuf;

fn which_nmcli() -> bool {
    which::which("zip").is_ok()
}

fn print_z() {
    let z = r#"
    ____
   /_  /
    / /_
   /___/
"#;
    let z = "abc";
    println!("{}", z.repeat(2));
}

#[cfg(test)]
mod test {
    use ratatui::crossterm::terminal;

    use super::*;

    #[test]
    fn test_which() {
        println!("{:?}", which_nmcli());
        println!("{:?}", terminal::size().unwrap());
        print_z();
    }
}
