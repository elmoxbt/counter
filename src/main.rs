use std::io;
use std::thread;


fn main() -> io::Result<()> {
    loop {
        println!("Enter a positive integer:");
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let number: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,   
        };

        if number < 1 {
            println!("Please enter a number greater than 0");
        break;
        } else if number == 20 {
            println!("That's a big number! Counting to {}:", number);
        } else if number > 20 {
            println!("Please enter a smaller number (20 or less).");
            continue;
        } else {
            println!("Counting to {}:", number);
        }

        let mut counter = 1;
        while counter <= number {
            println!("{}", counter);
        counter += 1;
        thread::sleep(std::time::Duration::from_secs(1));
    }
        break;
    }
    Ok(())
}
