use std::collections::HashMap;

use crate::{
    db::database,
    design_product::product,
    general_purpose::utility,
    crud_find::{new_product, search}
};

pub fn add_product(db_path : &str,inventory:  &mut HashMap<u32, product::Product>){
        println!("\n## Add New Product Information \n");
        let mut product_id_counter = match database::get_next_product_id(db_path)  
                                            {
                                            Ok(num) => num,
                                            Err(e) => {
                                                eprintln!("## Error getting next product ID: {}", e);
                                                panic!{"## Databast auto increment is not working Error"};
                                            }
                                            };
        let new_product_auto_increment = true;
        if let Some(new_product) = new_product::create_new_product(&mut product_id_counter, new_product_auto_increment) {
        let product_id = new_product.id;
        match database::save_to_database(db_path, &new_product) {
            Ok(_) => println!("## Product saved successfully to Database."),
            Err(e) => eprintln!("## Failed to save product to Database: {}", e),
        }

        inventory.insert(product_id, new_product); 
        let  product_detail = search::search_product_by_id(db_path, product_id);
        match product_detail{
            Ok(Some(product)) => {
                product::product_detail(&product);
                utility::ask_continue();
            }
            Ok(None) => {}
            Err(e) => {
                eprint!("## There is some issue while showing updating data {}", e);
            }
        }

        } else {
            println!("## Failed to add the product");
        }

}