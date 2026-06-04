pub fn ownership_rules()->(){
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2, s1 is no longer valid

    // println!("{}", s1); // This would cause a compile error because s1 has been moved
    {
        let s3 = s2; // s2 is moved to s3, s2 is no longer valid
        println!("s3: {}", s3); // This works fine
    }
    // println!("{}", s2); // This would cause a compile error because s2 has been moved
    // println!("{}", s3); // This would cause a compile error because s3 is dropped

    let x = 5;
    let y = x; // x is copied to y, both x and y are valid as they are primitive types that implement the Copy trait

    println!("x: {}, y: {}", x, y); // This works fine

}
pub fn stack_and_heap()->(){

    //data types whose size is known at compile time are stored on the stack, while data types whose size is not known at compile time are stored on the heap.  
    let s1 = String::from("hello"); // s1 is allocated on the heap
    let s2 = s1.clone(); // s2 is a clone of s1, also allocated on the heap

    println!("s1: {}, s2: {}", s1, s2); // This works fine because both s1 and s2 are valid


    let x = 5; // x is allocated on the stack
    let y = x; // y is a copy of x, also allocated on the stack

    println!("x: {}, y: {}", x, y); // This works fine because both x and y are valid
}


//can impl copy and clone for an enum if all its variants implement copy and clone 
#[derive(Debug)]
enum MyEnum {
   semeterr(u32),
   cgpa(f32),
}
impl Copy for MyEnum {
    fn copy(&self) -> Self {
        *self
    }   
}
impl Clone for MyEnum {
    fn clone(&self) -> Self {
        *self    }
}
// The Student enum cannot implement Copy because it contains a String, which does not implement Copy.
// However, we can implement Drop for Student to see when it gets dropped from memory.
#[derive(Debug,Clone)]
enum Student {
    Name(String),
    Age(u32),
    Grade(f32),
}
impl drop for Student {
    fn drop(&mut self) {
        println!("Dropping Student: {:?}", self);
    }
}

pub fn run(){
    let e1 = MyEnum::semeterr(85);
    let e2 = e1; // e1 is copied to e2, both e1 and e2 are valid because MyEnum implements Copy

    println!("e1: {:?}, e2: {:?}", e1, e2); // This works fine
}