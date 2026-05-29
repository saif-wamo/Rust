use std::collections::HashMap;

pub fn vector_prac() {

    let mut numbers: Vec<i32> = Vec::with_capacity(3);
    println!("Initial State: Length = {}, Capacity = {}", numbers.len(), numbers.capacity());

    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    println!("After Pushes: {:?}", numbers);


    match numbers.get(1) {
        Some(value) => println!("Element at index 1: {}", value),
        None => println!("Index 1 is out of bounds"),
    }

    match numbers.get(5) {
        Some(value) => println!("Element at index 5: {}", value),
        None => println!("Index 5 is out of bounds"),
    }


    if let Some(last_item) = numbers.pop() {
        println!("Popped from the back (O(1)): {}", last_item);
    }

    numbers.insert(0, 5); 
    println!("After inserting 5 at index 0: {:?}", numbers);

    let removed = numbers.remove(1);
    println!("Removed item at index 1: {}", removed);
    println!("Final Vector state: {:?}", numbers);
}

pub fn hashmap_prac() {
    
    let mut scores: HashMap<String, i32> = HashMap::new();

    let first_insert = scores.insert(String::from("Blue"), 10);
    println!("First insert of 'Blue': {:?}", first_insert);

    let second_insert = scores.insert(String::from("Blue"), 20);
    println!("Second insert of 'Blue' (overwrote old value): {:?}", second_insert);


    if let Some(score) = scores.get("Blue") {
        println!("Current score for 'Blue': {}", score);
    }

    
    scores.entry(String::from("Red")).or_insert(50);

    
    scores.entry(String::from("Blue"))
        .and_modify(|score| *score += 5)
        .or_insert(0);

    println!("Final HashMap weights: {:?}", scores);
}

use std::collections::HashSet;

pub fn hashset_prac() {
    
    let mut set_a: HashSet<i32> = HashSet::new();

    
    set_a.insert(1);
    set_a.insert(2);
    set_a.insert(1);

    println!("Set A contents: {:?}", set_a);

    
    let set_b: HashSet<i32> = vec![2, 3, 4].into_iter().collect();
    println!("Set B contents: {:?}", set_b);


    let intersect: Vec<&i32> = set_a.intersection(&set_b).collect();
    println!("Intersection: {:?}", intersect);

    
    let differ: Vec<&i32> = set_a.difference(&set_b).collect();
    println!("Difference: {:?}", differ);
}

use std::collections::BTreeMap;

pub fn btreemap_prac() {
    
    let mut registry = BTreeMap::new();

    // Insert keys out of numerical order
    registry.insert(30, "Alice");
    registry.insert(10, "Bob");
    registry.insert(20, "Charlie");
    registry.insert(40, "David");


    for (id, name) in &registry {
        println!("  ID: {} -> User: {}", id, name);
    }

    
    for (id, name) in registry.range(15..=35) {
        println!("  Found in Range -> ID: {}, Name: {}", id, name);
    }
}