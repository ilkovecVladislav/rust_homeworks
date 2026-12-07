fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    args.sort();

    for arg in args {
        println!("{arg}");
    }
}
