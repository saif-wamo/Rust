struct Meters(pub f64);
struct Miles(pub f64);

fn calculate_orbit(distance: Meters) {
    println!("Calculating orbit for {} meters...", distance.0);
}

pub fn run() {

    
    let distance_in_meters = Meters(6700.0);
    calculate_orbit(distance_in_meters); 
}