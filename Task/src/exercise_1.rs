pub fn fibonacii_recursion(n:i32)->i32{
    if n==1{
        return 0; 
    }
    else if n==2{
        return 1;
    }
    else {
        return fibonacii_recursion(n-1)+fibonacii_recursion(n-2);
    }
}
pub fn fibonacci(mut n: i32) -> i32 {
    let mut a = 0;
    let mut b = 1;
    let mut ans = 0;

    if n == 1 { return a; }
    if n == 2 { return b; }

    let result = loop {
        ans = a + b;
        a = b;
        b = ans;
        n -= 1;

        if n <= 2 {
            break ans;
        }
    };

    result
}
pub fn fizz_buzz(n:i32){
    for i in 1..n+1{
        if i%3==0 && i%5==0{
            println!("Buzz");
        }
        else if i%3==0{
            println!("Fizz");
        }
        else if i%5==0{
            println!("Fizz");
        }
        else {
            println!("{i}");
        }
    }
}
pub fn fizz_buzz_recusrion(n:i32){
    if n!=0{
        fizz_buzz_recusrion(n-1);
        if n%3==0 && n%5==0{
            println!("Buzz");
        }
        else if n%3==0{
            println!("Fizz");
        }
        else if n%5==0{
            println!("Fizz");
        }
        else {
            println!("{n}");
        }
        
    }
}