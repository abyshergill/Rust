// This file is find the products inside the 
// Find by id 
// Find by name

use crate::{
    design_product::{ arch, product },
    crud_find::search,
    general_purpose::utility::{ask_continue, user_input_to_u32, string_input}
};


pub fn find_product(db_path: &str){
    let user_serach_choice = arch::find_product();

    //Find product by id
    if user_serach_choice == 1 {
        let product_id = user_input_to_u32("## Enter Product ID : ");
        println!("## User input is {}", product_id);
        let product_detail = search::search_product_by_id(db_path, product_id);
        match product_detail{
            Ok(Some(product))=> {
                product::product_detail(&product); 
                ask_continue();          
             }
            Ok(None) => {
                println!("## Product not found with ID: {}  ", product_id);
                ask_continue();
            },
            Err(e) => {
                eprint!("## There is some issue While finding the product{}", e);
            }
            };
    }   

    // find product by Name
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
                }
                ask_continue();
            }
            Err(e) => eprintln!("\n## Failed to retrieve products from the database: {}", e),
        };
        }

} 
