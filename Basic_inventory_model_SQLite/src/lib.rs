pub mod first_page;
// First page or main load after main.rs run

pub mod configuration;
// This help to read the database path from config file

pub mod crud_find;
// This contain all the CRUD operation as well as serach opration

pub mod db;
// This module deal with database operation
// 1. get_database_path() -> config::Config
// 2. get_next_product_id(db_path: &str)-> Result<u32>
// 3. save_to_database(db_path: &str, new_product: &product::Product) -> Result<()> 
// 4, update_product(db_path: &str, updated_product : &product::Product) -> Result<()>
// 5. delete_product_from_db(db_path: &str, product_id : u32)-> Result<()>
// 6. get_all_products(db_path: &str)-> Result<Vec<Product>>


pub mod general_purpose;
//This contain utility file which have multiple use
// 1. get_input(prompt: &str) --> Take pompt same line and give string after trim
// 2. user_input_to_u32(prompt : &str)-> u32
// 3. other_program_option(user_press : String) -> bool --> Control bottom menu
// 4. ask_continue()  --> Then pass input to bottom menu

pub mod design_product;
// This module contain arch and product 
// Arch will provide how the CLI will look
// product will povide the product struct as well some basic design