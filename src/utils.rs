pub fn generate_z_art(count: usize) -> String {
    let z_lines = ["  ____  ", " /_  /  ", "  / /_  ", " /___/  "];

    let mut result = String::new();
    for line in z_lines {
        result.push_str(&line.repeat(count));
        result.push('\n');
    }

    result
}

#[test]
fn test_generate_z() {
    println!("{}", generate_z_art(5));
}
