use std::fs::metadata;
use std::io;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let mut input = String::new();
    _ = io::stdin().read_line(&mut input);
    input = input.replace('\n', "");
    let path = Path::new(&input);

    if path.exists() {
        let md = metadata(path).unwrap();
        if md.is_file() {
            println!("success");
        } else {
            println!("failure");
        }
    } else {
        println!("failure");
    }

    Ok(())
}
