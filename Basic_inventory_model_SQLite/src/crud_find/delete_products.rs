// This file delete the entries 
// Directly delete by id 
// Delete by name, Ask name search name inside the database then delete by id. 

use crate::{
    crud_find::search,
    db::database,
    design_product::{product, arch},
    general_purpose::utility::{user_input_to_u32, string_input},
    general_purpose::utility,
};


fn delete_product_by_id(db_path: &str){
        let product_id = user_input_to_u32("## Enter Product ID : ");
        println!("## User input is {}", product_id);
        let product_detail = search::search_product_by_id(db_path, product_id);
        match product_detail{
            Ok(Some(product))=> {
                product::product_detail(&product);

                println!("\n## Are you sure you want to delete product with ID {}? (yes/no): ", product_id);
                let user_confimration = utility::get_input("## Enter your Choice :");
                if user_confimration.to_lowercase() == "yes" {
                    match database::delete_product_from_db(db_path, product_id) {
                        Ok(_) => {
                            println!("\n## Product with ID {} deleted successfully.", product_id);
                            utility::ask_continue();
                        }
                        Err(e) => eprintln!("\n ## Failed to delete product: {}", e),
                    }
                } else if user_confimration.to_ascii_lowercase() == "no" {
                    println!("\n ## Deletion cancelled.");
                } else {
                    println!("\n ## Invalid Choice ");
                }
            }
            Ok(None) => {
                println!("## Product not found with ID: {} After updaation", product_id);
            },
            Err(e) => {
                eprint!("## There is some issue While finding the product{}", e);
            }
            };
}


pub fn delete_product(db_path: &str){
    let user_serach_choice = arch::delete_product();
    //First Search by ID then Delete 
    if user_serach_choice == 1 {
        delete_product_by_id(db_path);
    }   

    //First Search by Name then Delete by ID 
    if user_serach_choice == 2 {
        let userinput = string_input("## Enter Product Name : ");
        println!("## User input is {}", userinput);
        let product_detail_result = search::search_product_by_name(db_path, userinput);
        match product_detail_result{
            Ok(products) => {
                if products.is_empty() {
                    println!("## No products found in the database.");
                } else {
                    arch::product_detail_head();
                    for prod in products {
                        product::product_detail_all(&prod);
                    }
                    arch::product_detail_tail();
                    //delete_product_by_id(db_path);
                }
            }
            Err(e) => eprintln!("\n## Failed to retrieve products from the database: {}", e),
        };
        }

} 
