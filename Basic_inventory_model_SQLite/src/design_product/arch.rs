/* This file Maintain CLI Interface aka looks Each Time User Choose Options */

use crate::general_purpose::{
    utility,
    utility::{ get_input, clear_screen},
};
// Main Architect
pub fn architecture()->i8{
    clear_screen();
    println!("===========================================================================");
    println!("########## Welcome to Jain Todermal Inventory Management System ##########\n");
    println!("# Press 1 : Add Product");
    println!("# Press 2 : Update Product");
    println!("# Press 3 : Delete Product");
    println!("# Press 4 : Find Product");
    println!("# Press 5 : Get All Product");
    println!("\n\n\n\n\n");
    product_detail_tail();
    let user_input = loop{
        let user_press = get_input("## Enter your choice : ");
        match user_press.parse::<i8>(){
            Ok(num) => {
                    if num >= 1 && num <=5{
                        break num
                    } else {
                        println!("## Invalid Choice Try again")
                    }
                },
            Err(_) => {
                if !utility::other_program_option(user_press){
                    continue;
                }
            }
        };
    };
    user_input
}

pub fn search()->i8{
    clear_screen();
    println!("======================================================");
    println!("########## Jain Todermal IMS | Update ################");
    println!("############ Find and Update the Product##############\n");
    println!("# Press 1 : Update by Id");
    println!("# Press 2 : Update by Product Name");
    println!("\n\n\n\n\n");
    product_detail_tail();
    let user_input = loop{
        let user_press = get_input("## Enter your choice : ");
        match user_press.parse::<i8>(){
            Ok(num) => {
                    if num >= 1 && num <=2{
                        break num
                    } else {
                        println!("## Invalid Choice Try again")
                    }
                },
            Err(_) => {
                if !utility::other_program_option(user_press){
                    continue;
                } 
            }
        };
    };
    user_input
}


pub fn find_product()->i8{
    clear_screen();
    println!("======================================================");
    println!("########## Jain Todermal IMS | Update ################");
    println!("############ F The product Information ###########\n");
    println!("# Press 1 : Find Product by Id");
    println!("# Press 2 : Find Product by Name");
    println!("\n\n\n\n\n");
    product_detail_tail();
    let user_input = loop{
        let user_press = get_input("## Enter your choice : ");
        match user_press.parse::<i8>(){
            Ok(num) => {
                    if num >= 1 && num <=2{
                        break num
                    } else {
                        println!("## Invalid Choice Try again")
                    }
                },
            Err(_) => {
                if !utility::other_program_option(user_press){
                    continue;   
                }
            }
        };
    };
    user_input
}


pub fn view_all_products() {
    clear_screen();
    println!("\n=======================================================");
    println!("########## Jain Todermal IMS | All Products ##########");
    println!("\n## Fetching all products from the database...\n");
}

pub fn delete_product()-> i8{
    clear_screen();
    println!("\n=======================================================");
    println!("########## Jain Todermal IMS | Delete ################");
    println!("########## Delete a Product by ID ##################\n");
    println!("# Press 1 : Delete by Id");
    println!("# Press 2 : Find Product by Name then Delete by ID");
    println!("\n\n\n\n\n");
    product_detail_tail();
    let user_input = loop{
        let user_press = get_input("## Enter your choice : ");
        match user_press.parse::<i8>(){
            Ok(num) => {
                    if num >= 1 && num <=2{
                        break num
                    } else {
                        println!("## Invalid Choice Try again")
                    }
                }
            Err(_) => {
                if !utility::other_program_option(user_press){
                    continue;
                }

            }
        };
    };
    user_input
}

pub fn product_detail_head(){
    println!(" =============================PRODUCT DETAIL=============================");
    println!("{:<15}{:<15}{:<15}{:<15}{:<15}","| ID","  | NAME","   | DESCRIPTION","   | PRICE","    | QUANTITY");
    println!(" ------------------------------------------------------------------------");
}

pub fn product_detail_tail(){
    println!(" ------------------------------------------------------------------------");
    println!(" | M : Main Page | A: Add | U : Update | D: Delete | Q : Quit | F: Find |");
    println!(" ========================================================================");
}