use std::fs::File;
use std::io::Read;
use std::io;
use thiserror::Error;
pub fn open_file(){
    let f=File::open("hello.txt");
    let f=match f {
        Ok(file)=>file,
        Err(error)=>{
            panic!("Problem opening the file: {:?}",error);
        }
    };
}
pub fn open_and_read_file()->Result<String, io::Error>{
    let mut f=File::open("hello.txt")?;
    let mut s=String::new();
    match f.read_to_string(&mut s){
        Ok(_)=>return Ok(s),
        Err(error)=>{
            panic!("Problem reading the file: {:?}",error);
        }
        
    }
}
#[derive(Error, Debug)]
pub enum DataError {
    #[error("The requested item ID {0} was not found in the database.")]
    NotFound(u64),

    #[error("Database connection failed: {source}")]
    Disconnect {
        #[from] 
        source: io::Error,
    },

    #[error("Unknown data processing error")]
    Unknown,
}
pub fn fetch_data(id: u64) -> Result<String, DataError> {
    // Simulated DB lookup
    if id == 404 {
        return Err(DataError::NotFound(id));
    }
    
    // Triggering a real IO error. Because of #[from], the `?` automatically converts io::Error -> DataError
    let _file = File::open("nonexistent_db.db")?; 
    
    Ok(String::from("Success data"))
}

use anyhow::{Context, Result};
fn read_config() -> Result<String> {

    let mut file = File::open("settings.json")
        .context("Unable to locate settings.json configuration file")?;
    let mut settings = String::new();
    std::io::Read::read_to_string(&mut file, &mut settings)?; 
    
    Ok(settings)
}

pub fn anyhow_error() {
    if let Err(err) = read_config() {
        eprintln!("Application Error: {:?}", err); 
    }
}