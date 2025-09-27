use crate::{
    design_product::product,
    general_purpose::utility::get_input,
};

pub fn create_new_product(next_id :&mut u32, new_product_auto_increment : bool) -> Option<product::Product> {
    // Product ID
    let id = *next_id;
    if new_product_auto_increment{
        *next_id +=1;
    }
    
    // Product NAME
    let name = loop{
         let product_name = get_input("## Enter the Product Name                   : ");
         if product_name.len() > 15 {
            println!("Product name can not be more than 15 characters");
            continue;
         }else if product_name.is_empty(){
            println!("Product name can not be emplty");
            continue;
         }else {
            break product_name
         }
    };
    // Product DESCRIPTION
    let description = loop {
        let description_input = get_input("## Enter the product description {optional} : ");
        if description_input.len() > 15 {
            println!("Descritption length can not be exceeed 15 characters");
            continue;
        }
        if description_input.is_empty() {
            break None;
        } else {
            break Some(description_input);
        };
    };

    // Product PRICE
    let price = loop {
        let product_price = get_input("## Enter the Product Price                  : ");
        match product_price.parse::<f32>() {
            Ok(num) => break num,
            Err(_) => {
                println!("## There is some issue with your Product Price ");
                continue;
            },
        };
    };

    // Product QUANTITY
    let quantity = loop {
        let product_quantity = get_input("## Enter Product Quantity                   : ");
        match product_quantity.parse::<u32>() {
            Ok(num) => break num,
            Err(_) => {
                println!("## There is some issue with your Product Quantity");
                continue;
            },
        };
    };

    Some(product::Product {
        id,
        name,
        description,
        price,
        quantity,
    })
}