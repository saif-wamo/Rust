use thiserror::Error;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
// enum env_var {
//     db(String, String),
//     port(u16),
//     debug(bool),
// }
#[derive(Error,Debug)]
enum ConfigError {
    #[error("Missing configuration key")]
    MissingKey,
    #[error("Invalid port value: {0}")]
    InvalidPort(String),
    #[error("Port out of range: {attempted}")]
    PortOutOfRange { attempted: u32 },
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error)
}
fn read_config() -> Result<String, ConfigError> {
    let mut file = File::open("config.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn parse_config(raw: &str) -> Result<HashMap<String, String>, ConfigError> {
    let mut configs = HashMap::new();
    for line in raw.lines() {

        let (key, value) = line.split_once(':').ok_or(ConfigError::MissingKey)?;

        match key.trim() {
            "db" => {configs.insert("db".to_string(), value.trim().to_string());}
            "port" => {
                let port_str = value.trim();
                let port_num: u32 = port_str.parse().map_err(|_| ConfigError::InvalidPort(port_str.to_string()))?;
                if port_num > 65535 {
                    return Err(ConfigError::PortOutOfRange { attempted: port_num });
                }
                configs.insert("port".to_string(), port_num.to_string());
            },
            "debug" => {configs.insert("debug".to_string(), value.trim().to_string());}
            _ => {configs.insert("unknown".to_string(), line.to_string());}
        }
    }
    Ok(configs)
}
pub fn run() {
    // let env = env_var::db(String::from("localhost"), String::from("password"));
    // let mut env_vars = Vec::new();
    // env_vars.push(env);
    // env_vars.push(env_var::port(8080));
    // env_vars.push(env_var::debug(true));

    
    let raw_config=read_config();
    let configs=match raw_config {
        Ok(content)=>{
            match parse_config(&content){
                Ok(configs)=>{
                    configs
                },
                Err(error)=>{
                    println!("Error parsing config: {:?}",error);
                    return;
                }
            }
        },
        Err(error)=>{
            println!("Error reading config file: {:?}",error);
            return;
        }
    };
    for (key, value) in &configs {
        println!("Config key: {}, value: {}", key, value);
    }
    // for env in configs {
    //     match env.split_once(':') {
    //         Some(("db", cred))if cred == "localhost,password" => println!("Database config: localhost with password{cred}"),
    //         Some(("port", port)) if port.parse::<u16>().unwrap() == 8080 => println!("Port config: {}", port),
    //         Some(("debug", state)) => println!("Debug mode config: {}", state),
    //         _ => println!("Unknown configuration: {}", env),
    //     }
    // }
}
