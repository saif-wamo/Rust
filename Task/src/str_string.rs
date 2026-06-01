pub fn string_man(input:&str)->String{
    let mut result=String::new();
    
    for c in input.chars(){
        if c.is_uppercase(){
            result.push(c.to_ascii_lowercase());
        }
        else if c.is_lowercase(){
            result.push(c.to_ascii_uppercase());
        }
        else{
            result.push(c);
        }
    }
    let slice: &str = &result[0..5];
    return slice.to_string();
}