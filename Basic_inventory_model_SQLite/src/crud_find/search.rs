use rusqlite::Connection;

use crate::design_product::product;

pub fn search_product_by_id(db_path : &str, product_id: u32)-> Result<Option<product::Product>, rusqlite::Error>{
    let conn = Connection::open(db_path)?;

    let mut stmt = conn.prepare(
        "SELECT id, name, description, price, quantity FROM products WHERE id = ?1",
    )?;

    let mut rows = stmt.query(rusqlite::params![product_id])?;
    if let Some(row) = rows.next()? {
        let found_product = product::Product {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            price: row.get(3)?,
            quantity: row.get(4)?,
        };
        Ok(Some(found_product))
    } else {
        Ok(None)
    }
        
} 

pub fn search_product_by_name(db_path: &str, product_name: String)-> Result<Vec<product::Product>, rusqlite::Error>{
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, name, description, price, quantity FROM products WHERE name = ?1")?;
    let product_iter = stmt.query_map([&product_name],|row| {
        Ok(product::Product {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            price: row.get(3)?,
            quantity: row.get(4)?,
        })
    })?;
    let mut products = Vec::new();
    for product_result in product_iter {
        let prod = product_result?;
        products.push(prod);
    }
    Ok(products)
}
     
