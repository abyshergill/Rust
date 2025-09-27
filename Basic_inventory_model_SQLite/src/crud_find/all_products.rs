use crate::{
    general_purpose::utility,
    design_product::{ arch, product },
    db::database
};

pub fn get_all(db_path: &str){
    arch::view_all_products();
    let get_all = database::get_all_products(db_path);
    match get_all{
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
            utility::ask_continue();
        }
        Err(e) => eprintln!("\n## Failed to retrieve products from the database: {}", e),
    }
}

