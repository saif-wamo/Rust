use Task::str_string;

#[test]
fn test_str() {
    let result=str_string::string_man("Hello");
    assert_eq!(result,"hELLO");
    
}
#[test]
#[should_panic]
fn check_panic() {
    panic!("Checking the panic")
    
}
