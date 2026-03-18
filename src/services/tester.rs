


pub enum Color {
  Blue,
  Purple,
  Brown
}

pub fn test_fn(s : String){
  println!("this is a test: {:#?}", s);
}

pub fn match_color(c : Color) -> String{

  match c {
    Color::Blue => "blue".to_string(),
    Color::Brown =>"brown".to_string(),
    Color::Purple => "purps".to_string(),
    _ => "default".to_string()
  }

}