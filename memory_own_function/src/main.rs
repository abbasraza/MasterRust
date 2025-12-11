fn main() {
    let s1 = String::from("hello");
    call_function(s1);
    println!("{}", s1); // This would cause a compile-time error because s1 is no longer valid
    
}

fn call_function(s: String) {
    println!("{}", s);
}   