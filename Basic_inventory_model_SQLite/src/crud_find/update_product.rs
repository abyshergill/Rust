use crate::{
    design_product:: { arch, product },
    db::database,
    crud_find::{ search, new_product},
    general_purpose::utility::{user_input_to_u32, string_input, ask_continue}
};


fn update_by_product_id(db_path: &str){
        let mut product_id = user_input_to_u32("## Enter Product ID You Want to Update: ");
        println!("## User input is {}", product_id);
        let product_detail = search::search_product_by_id(db_path, product_id);
        match product_detail{
            Ok(Some(product))=> {
                product::product_detail(&product);
                let new_product_auto_increment = false;
                if let Some(new_product) = new_product::create_new_product(&mut product_id, new_product_auto_increment) {
                match database::update_product(db_path, &new_product) {
                    Ok(_) => {
                        println!("## Product update successfully");
                        ask_continue();
                    }
                    Err(e) => eprintln!("## Failed to update product |  Error : {}", e),
                }
                }             
             }
            Ok(None) => {
                println!("## Product not found with ID: {} After updation", product_id);
            },
            Err(e) => {
                eprint!("## There is some issue While finding the product{}", e);
            }
            };
}


pub fn find_product(db_path: &str){
            let user_serach_choice = arch::search();
                //Search by ID
                if user_serach_choice == 1 {
                    update_by_product_id(db_path);
                }   

                // Search By Name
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
                                update_by_product_id(db_path);
                            }
                        }
                        Err(e) => eprintln!("\n## Failed to retrieve products from the database: {}", e),
                    };
                }
            }