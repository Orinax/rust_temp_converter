fn main() {
    println!("Please make a choice: ");
    println!("  [f] Convert Fahrenheit to Celcius.");
    println!("  [c] Convert Celcius to Fahrenheit.");
    let choice = get_text_input();

    if choice == "f" {
        println!("Please enter a temperature in Fahrenheit: ");
        let user_input = get_num_input();
        let celcius: f64 = f_to_celcius(user_input);
        println!("{user_input} degrees Fahrenheit coverts to {celcius} degrees Celcius.");
    } else if choice == "c" {
        println!("Please enter a temperature in Celcius: ");
        let user_input = get_num_input();
        let fahrenheit: f64 = c_to_fahrenheit(user_input);
        println!("{user_input} degrees Celcius coverts to {fahrenheit} degrees Fahrenheit");
    }
}

fn get_text_input() -> String {
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Can not read user input.");
    let cleaned_input = input.trim().to_string();
    cleaned_input
}

fn get_num_input() -> f64 {
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Can not read user input.");
    let number: f64 = input.trim_end().parse().expect("Not a number!");
    number
}

fn f_to_celcius(ftemp: f64) -> f64 {
    let ctemp: f64 = (ftemp-32.0) * 5.0/9.0;
    ctemp
}

fn c_to_fahrenheit(ctemp: f64) -> f64 {
    let ftemp: f64 = (ctemp * (9.0/5.0)) + 32.0;
    ftemp
}
