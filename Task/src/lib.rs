pub mod exercise_1;
pub mod struc;
pub mod closure;
pub mod option_prac;
pub mod excercise_3;
pub mod match_prac;
pub mod myhashmap;

pub mod iterator;
pub mod adapter;
pub mod error_handling;
pub mod exercise_2;
pub mod excercise_4;
pub mod excercise_5;
pub mod excercise_6;
pub mod borrow_and_refrence;
pub mod std_traits;
pub mod lifetime;
pub mod new_type_design;
pub mod type_state_design;
pub mod builder_design;

///
///```
/// use Task::str_string;
/// let a=str_string::string_man("Hello");
/// assert_eq!(a,"hELLO");
///```
pub mod str_string;
// fn main() {
    // println!("Fibonacci Through loop");
    // let mut x= task1::fibonacci(4);
    // println!("4 number in fibonacii is {}",x);
    // println!("Fibonacci Through recursion");
    // x=task1::fibonacii_recursion(4);
    // println!("4 number in fibonacii is {}",x);
    // println!("Fizz Buzz Through loop");
    // task1::fizz_buzz(15);
    // println!("Fizz Buzz Through recursion");
    // task1::fizz_buzz_recusrion(15);
    // struc::test_struct();
    // struc::test_struct();

    // let a=option_prac::teste_option_enum();
    // println!("Option enum value: {:?}",a.unwrap());

    // let screen =vec![
    //     excercise_2::Component::Label("Hello, World!".to_string()),
    //     excercise_2::Component::Button { text: "Click Me".to_string(), is_enabled: true },
    //     excercise_2::Component::Slider { current_value: 50.0, max_value: 100.0 },
    //     excercise_2::Component::Divider,
    // ];
    // excercise_2::render_component(&screen[0]);
    // excercise_2::render_component(&screen[1]);
    // excercise_2::render_component(&screen[2]);
    // excercise_2::render_component(&screen[3]);

    // let player=(5,3,2);
    // let destination=(10,10,10);
    
    // let result=match_prac::compare(player, destination);
    // println!("{}",result);

    // let mut network_stream=vec![30,60,20,10,100];
    // match_prac::check_network_stream(network_stream);

    // match_prac::destruct_prac();

    // match_prac::destruct_prac2();
    
    // myhashmap::vector_prac();
    // myhashmap::hashmap_prac();
    // myhashmap::hashset_prac();
    // myhashmap::btreemap_prac(); 

    // let input="Hello, World!";
    // let result=str_string::string_man(input);
    // result.to_uppercase();
    // println!("Result: {}", result);

    // iterator::iter_prac();
    // iterator::iter_mut_prac();
    // iterator::into_iter_prac();

    // adapter::adapter_prac();
    // adapter::filter_adapter_prac();
    // adapter::take_adapter_prac();
    // adapter::fold_adapter_prac();
    // adapter::enumerate_adapter_prac();
    // adapter::zip_adapter_prac();
    // adapter::flat_map_adapter_prac();

    // error_handling::open_file();
    // let s=error_handling::open_and_read_file();
    // match s {
    //     Ok(content)=>{
    //         println!("File content:\n{}",content);
    //     },
    //     Err(error)=>{            
    //         println!("Error reading the file: {:?}",error);
    //     } 
    // };
    // error_handling::anyhow_error();
    // let r=error_handling::fetch_data(404);
    // match r {
    //     Ok(content)=>{
    //         println!("Fetched data:\n{}",content);
    //     },
    //     Err(error)=>{            
    //         println!("Error fetching data: {:?}",error);
    //     } 
    // }


    // excercise_4::run();
    // excercise_5::run();
    // excercise_6::run();

    // iterator::test_iterators();

    // borrow_and_refrence::prac();
    

    // std_traits::run();
    // lifetime::run();


    // newTypedesign::run();
    // type_state_design::run();
    // builder_design::run();

    // adapter::flat_map_adapter_prac();
//     borrow_and_refrence::prac();
// }

