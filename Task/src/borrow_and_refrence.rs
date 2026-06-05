pub fn prac(){

    let mut a= String::from("Rust");
    let b: &str=&a[1..3]; // Borrowing a reference to a
    println!("a: {}, b: {}", a, b); // Both a and b can
    let c=&a; // Borrowing another reference to a
    println!("a: {}, b: {}, c: {}", a, b, c); // All three can be used here

    
    let e=&mut a; // Borrowing a mutable reference to a
    
    *e=String::from("Programming"); // Modifying a through the mutable reference
    //cant use a now because we have a mutable reference to it, but we can use e
    println!("e: {}", e); 
    //e scope ends here, so we can use a again due NLL (Non-Lexical Lifetimes)
    println!("a: {}",a)//

}