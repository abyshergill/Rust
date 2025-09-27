use std::collections::HashMap;
use crate::{
    crud_find::{ update_product, delete_products, find_products, all_products, add_products},
    db::database,
    design_product::{ arch, product},
};

pub fn first_page(){
    let mut inventory: HashMap<u32, product::Product> = HashMap::new();
    let config = database::get_database_path();
    let user_input = arch::architecture();
    loop {
            println!("## User Input is {}", user_input);
            if user_input == 1i8{
                add_products::add_product(&config.database_path, &mut inventory);
            } else if user_input == 2i8{
                update_product::find_product(&config.database_path);
            } else if user_input == 3i8{
                delete_products::delete_product(&config.database_path);
            }else if user_input == 4i8{
                find_products::find_product(&config.database_path);
            }else if user_input == 5i8{
                all_products::get_all(&config.database_path);
            }
        }

}