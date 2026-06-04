pub fn iter_prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let mut iter = numbers.iter();
    
    println!("First element: {:?}", iter.next());
    println!("Second element: {:?}", iter.next());
    println!("Third element: {:?}", iter.next());
    println!("Fourth element: {:?}", iter.next());
    println!("Fifth element: {:?}", iter.next());
    println!("Sixth element: {:?}", iter.next());
   
}
pub fn iter_mut_prac(){
    let mut numbers = vec![1, 2, 3, 4, 5];
    for num in numbers.iter_mut() {
        *num *= 2; // Double each element
    }
    println!("Doubled numbers: {:?}", numbers);
}
pub fn into_iter_prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let consumed: Vec<_> = numbers.into_iter().map(|x| x * 2).collect();
    println!("Consumed and doubled numbers: {:?}", consumed);
}
pub fn prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let num2=vec![6,7,8,9,10];

    let combine=num2.iter().chain(numbers.iter());
    for num in combine {
        println!("{}",num);
    }
}
pub fn test_iterators(){
    prac();
}