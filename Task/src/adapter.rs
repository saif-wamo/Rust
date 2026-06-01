pub fn adapter_prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let mut iter = numbers.iter();
    
    let doubled: Vec<_> = iter.map(|x| x * 2).collect();    
    println!("Doubled numbers: {:?}", doubled);
}
pub fn filter_adapter_prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let even_numbers: Vec<_> = numbers.iter().filter(|&x| x % 2 == 0).collect();
    println!("Even numbers: {:?}", even_numbers);
}
pub fn take_adapter_prac(){
    let numbers = vec![1, 2, 3, 4, 5    ];
    let first_three: Vec<_> = numbers.iter().take(3).collect();
    println!("First three numbers: {:?}", first_three);
}
pub fn fold_adapter_prac(){
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().fold(0, |acc, &x| acc + x);
    println!("Sum of numbers: {}", sum);
}
use std::collections::HashMap;
pub fn enumerate_adapter_prac(){
    let numbers = HashMap::from([(0, "zero"), (1, "one"), (2, "two"), (3, "three")]);
    for (index, value) in numbers.iter().enumerate() {
        println!("Index: {}, Key: {}, Value: {}", index, value.0, value.1);
    }
}

pub fn zip_adapter_prac(){
    let numbers = vec![1, 2, 3];
    let letters = vec!['a', 'b', 'c','d'];
    let zipped: Vec<_> = numbers.iter().zip(letters.iter()).collect();
    println!("Zipped pairs: {:?}", zipped);
}
pub fn flat_map_adapter_prac(){
    let numbers = vec![1, 2, 3];
    let expanded: Vec<_> = numbers.iter().flat_map(|&x| vec![x, x * 10]).collect();
    println!("Expanded numbers: {:?}", expanded);
}