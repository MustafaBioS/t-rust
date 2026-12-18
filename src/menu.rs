use std::io::{self, Write};

pub fn menu() -> io::Result<Option<u64>> {
    println!("\n  T-RUST   /   Moonlight treasure hunt\n");
    println!("  Hunt three chests per stage, from moonrise to dawn.");
    println!("  Jump into blue gems for 25 gold each.\n");
    println!("  1  Random map\n  2  Quit\n  3  Enter a seed\n");
    loop {
        print!("  Choose > ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim() {
            "1" => return Ok(Some(rand::random())),
            "2" | "q" => return Ok(None),
            "3" => {
                print!("  Seed > ");
                io::stdout().flush()?;
                line.clear();
                if io::stdin().read_line(&mut line)? == 0 {
                    return Ok(None);
                }
                match line.trim().parse() {
                    Ok(seed) => return Ok(Some(seed)),
                    Err(_) => println!("  Use a whole number from 0 to {}.", u64::MAX),
                }
            }
            _ => println!("  Choose 1, 2 or 3."),
        }
    }
}
