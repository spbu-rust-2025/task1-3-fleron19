use std::io;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let mut input = String::new();
    _ = io::stdin().read_line(&mut input);
    input = input.replace('\n', "");
    let path = Path::new(&input);
    // Check if file exists
    if path.exists() {
        println!("success");
    } else {
        println!("failure");
    }
    
    Ok(())
}
