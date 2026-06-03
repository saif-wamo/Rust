// enum env_var {
//     db(String, String),
//     port(u16),
//     debug(bool),
// }

pub fn run() {
    // let env = env_var::db(String::from("localhost"), String::from("password"));
    // let mut env_vars = Vec::new();
    // env_vars.push(env);
    // env_vars.push(env_var::port(8080));
    // env_vars.push(env_var::debug(true));

    let raw_configs = vec!["db:localhost,password", "port:8080", "debug:true", "unknown_key:xyz"];

    for env in raw_configs {
        match env.split_once(':') {
            Some(("db", cred))if cred == "localhost,password" => println!("Database config: localhost with password{cred}"),
            Some(("port", port)) if port.parse::<u16>().unwrap() == 8080 => println!("Port config: {}", port),
            Some(("debug", state)) => println!("Debug mode config: {}", state),
            _ => println!("Unknown configuration: {}", env),
        }
    }
}
