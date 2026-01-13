fn take_ownership(s: String) {
    println!("Inside function: {}", s);
}

fn main() {
    let message = String::from("Hello Rust");

    take_ownership(message);

    // Uncomment this line and try to compile
     println!("{}", message);
}
