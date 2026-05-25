pub fn compare(player: (i32, i32, i32), destination: (i32, i32, i32)) -> &'static str {
    match player {
        (x, y, z) if x == destination.0 && y == destination.1 && z == destination.2 => {
            "Player is at the destination"
        }
        (x, y, z) if x < destination.0 && y < destination.1 && z < destination.2 => {
            "Player is below the destination"
        }
        (x, y, z) if x > destination.0 && y > destination.1 && z > destination.2 => {
            "Player is above the destination"
        }
        _ => "Player is in a different position relative to the destination",
    }
}
pub fn check_network_stream(mut network_stream: Vec<i32>) {
    while let Some(size) = network_stream.pop() {
        match size {
            0..=20 => println!("Low packet size: {} Mbps", size),
            21..=60 => println!("Standard packet size: {} Mbps", size),
            _ => {
                println!("Flag packet size: {} Mbps", size);
            }
        }
    }
}
struct ServerConfig {
    host: String,
    port: u16,
    username: String,
    password: String,
    timeout: u32,
}
pub fn destruct_prac() -> () {
    let config = ServerConfig {
        host: String::from("localhost"),
        port: 8080,
        username: String::from("admin"),
        password: String::from("secret123"),
        timeout: 30,
    };

    // TODO: Destructure config here into host, port, user, and pwd.
    // Ensure `timeout` is ignored.
    let ServerConfig {
        host,
        port,
        username: user,
        password: pwd,
        ..
    } = config;
    // This line should compile and run once your destructuring is correct:
    println!(
        "Connecting to {host}:{port} as {user} with password length {}.",
        pwd.len()
    );
}

enum UIEvent {
    Click { x: i32, y: i32 },
    KeyPress(char),
    Paste(String),
}
fn process_event(event: UIEvent) {
    // TODO: Write a match statement here to destructure `event` and print out a message for each variant.
    match event {
        UIEvent::Click { x, y } => println!("Click at position ({}, {})", x, y),
        UIEvent::KeyPress(key) => println!("Key pressed: {}", key),
        UIEvent::Paste(content) => println!("Content pasted: {}", content),
    }
}
pub fn destruct_prac2() {
    let click = UIEvent::Click { x: 150, y: 300 };
    let key = UIEvent::KeyPress('S');
    let paste = UIEvent::Paste(String::from("Hello Saif"));

    process_event(click);
    process_event(key);
    process_event(paste);
}
