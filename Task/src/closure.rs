#[allow(dead_code)]
fn add_one(arg: i32) -> i32 {
    return arg + 1;
}
#[allow(dead_code)]
fn do_twice<T>(f: T, arg: i32) -> i32
where
    T: Fn(i32) -> i32,
{
    return f(arg) + f(arg);
}

fn double(a: i32) -> i32 {
    a + a
}

fn ntimes<T>(f: T, n: i32) -> Box<dyn Fn(i32) -> i32>
where
    T: Fn(i32) -> i32 + 'static,
{
    Box::new(move |mut x| {
        for _ in 0..n {
            x = f(x);
        }
        x
    })
}
pub fn test_closures() {
    //  let add=|x,y|x+y;
    //  let result=add(12,11);
    //  let print_result=|| println!("{}",result);
    //  print_result();
    //  let a=person{first_name:"Never".to_string(),last_name:"mind".to_string()};

    // let mut s = String::from("hello");
    // let mut consume = ||{
    //     println!("In closure {}", s);
    // };
    // consume();
    // consume();

    // let x=5;
    // let y=do_twice(add_one, x);
    // println!("{y}");
    
    let mut x = 2;

    let quadruple = ntimes(double, x);

    x = quadruple(x);
    println!("{}", x);

}

