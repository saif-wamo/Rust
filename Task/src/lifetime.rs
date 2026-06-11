
struct UserPreview<'a> {
    username: &'a str,
}

struct Button<'a> {
    label: &'a str,
    on_click: Box<dyn Fn() + 'a>,
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}


fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &text[0..i];
        }
    }
    text
}


pub fn run() {
    let string1 = String::from("A very long sentence");
    {
        let string2 = String::from("Short");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is: '{}'", result);
    } 

    let phrase = String::from("Hello class!");
    let word = first_word(&phrase); 
    println!("The first word is: '{}'", word);

    let name_data = String::from("Professor_Rust");
    let preview = UserPreview { username: &name_data };
    println!("UserPreview username: {}", preview.username);

    let static_string: &'static str = "I never leave memory!";
    println!("Static string says: {}", static_string);


    let mut click_count = 0;

    let my_button = Button {
        label: "Click Me",
        on_click: Box::new(move || {
            println!("Button clicked! Event handler logic executed safely.");
        }),
    };
    (my_button.on_click)();
}