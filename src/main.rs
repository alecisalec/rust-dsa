mod services;

use services::{tester as tes};





fn main() {
    println!("Hello, world!");

    tes::test_fn("this is a string ".to_string());
    

    let strng: String = tes::match_color(tes::Color::Purple);

    println!("{}", strng);

}
