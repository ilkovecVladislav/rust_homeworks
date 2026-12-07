use std::io::{self, Read};

fn main() {
    let mut buffer = Vec::new();

    io::stdin()
        .read_to_end(&mut buffer)
        .expect("Failed to read input");

    let mut in_word = false;
    let mut words = 0;
    let mut lines = 0;

    for byte in buffer.iter() {
        if *byte == b'\n' {
            lines += 1;
        }
        if byte.is_ascii_whitespace() {
            in_word = false;
        } else if !in_word {
            in_word = true;
            words += 1;
        }
    }

    println!("{} {} {}", lines, words, buffer.len())
}
