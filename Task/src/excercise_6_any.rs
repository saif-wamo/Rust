use anyhow::{bail, Context, Result}; // 1. Import anyhow traits and macros
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;



fn read_config() -> Result<String> {
    let mut file = File::open("config.txt").context("Failed to open configuration file")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents).context("Failed to read configuration file contents")?;
    Ok(contents)
}

fn parse_config(raw: &str) -> Result<HashMap<String, String>> {
    let mut configs = HashMap::new();
    for line in raw.lines() {
        let (key, value) = line.split_once(':')
            .context("Line is missing a ':' separator")?;

        match key.trim() {
            "db" => {
                configs.insert("db".to_string(), value.trim().to_string());
            }
            "port" => {
                let port_str = value.trim();
                
                let port_num: u32 = port_str.parse().context(format!("Invalid port integer: '{}'", port_str))?;

                if port_num > 65535 {

                    bail!("Port out of range: attempted {}", port_num);
                }
                configs.insert("port".to_string(), port_num.to_string());
            }
            "debug" => {
                configs.insert("debug".to_string().context("Failed to insert debug config")?, value.trim().context("Failed to trim debug value")?.to_string().context("Failed to convert debug value to string")?);
            }
            _ => {
                configs.insert("unknown".to_string(), line.to_string());
            }
        }
    }
    Ok(configs)
}

pub fn run() {
    // 2. Look how clean the matching becomes!
    // Since both functions return an anyhow::Result, we can use standard pattern matching,
    // or we can even use ? if run() itself returned a Result.
    
    let configs = match read_config().and_then(|content| parse_config(&content)) {
        Ok(configs) => configs,
        Err(error) => {
            // "{:?}" prints the full error chain, including your custom context messages!
            println!("Configuration Error: {:?}", error);
            return;
        }
    };

    for (key, value) in &configs {
        println!("Config key: {}, value: {}", key, value);
    }
}