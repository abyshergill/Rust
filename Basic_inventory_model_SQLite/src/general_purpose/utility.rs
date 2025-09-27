use std::io::Write;
use std::collections::HashMap;

use std::{
    io, process
};

use crate::{
    crud_find::{delete_products, find_products, update_product, add_products},
    design_product::product,
    db::database,
    general_purpose::utility,
    first_page
};


pub fn get_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flush");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}


pub fn user_input_to_u32(prompt : &str)-> u32{
    loop {
        let product_id = get_input(prompt); 
        match product_id.parse::<u32>(){
            Ok(num) => return num,
            Err(_) => {
                println!("  Something wrong with your product id");
                continue;
            },
        };
    };
}

pub fn string_input(prompt : &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flusht stream line");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read from stream line");
    input.trim().to_string()
}

pub fn other_program_option(user_press : String) -> bool{
        let config = database::get_database_path();
        if user_press.to_lowercase() == "q"{
        println!("Program Exist Successfully");
        process::exit(0);
        }else if (user_press.to_lowercase()) == "m"{
            first_page::first_page();     
            true 
        }else if(user_press.to_lowercase()) == "d"{
            delete_products::delete_product(&config.database_path);
            true
        }else if(user_press.to_lowercase()) == "f"{
            find_products::find_product(&config.database_path);
            true
        }else if(user_press.to_lowercase()) == "u"{
            update_product::find_product(&config.database_path);
            true
        }else if(user_press.to_lowercase()) == "a"{
            let mut inventory: HashMap<u32, product::Product> = HashMap::new();
            add_products::add_product(&config.database_path, &mut inventory);
            true
        }
        else {
        println!("## Invalid choice Try again");
        true 
        }
}


pub fn ask_continue(){
    loop{
        println!("\n## Do you want to continue the program (yes/no): ");
        let user_confimration = utility::get_input("## Write Your Choice : ");
        if user_confimration.to_lowercase() == "yes" {
            other_program_option(String::from("m"));
        } else if user_confimration.to_ascii_lowercase() == "no" {
            other_program_option(String::from("q"));
        } 
        println!("\n ## Invalid Choice ");
    }
}

pub fn clear_screen(){
    if let Err(e) = clearscreen::clear() {
        eprintln!("Failed to clear screen: {}", e);
    }
}