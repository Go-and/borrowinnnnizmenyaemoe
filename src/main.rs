fn main() {
    let mut greeting = String::from("Hello");
    
    change_string(&mut greeting); // Можем изменить через &mut ссылку
    println!("{}", greeting); // Напечатает "Hello, world!"
}

fn change_string(s: &mut String) {
    s.push_str(", world!");
}
