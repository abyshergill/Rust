use rusqlite::{Connection, Result};
use crate::configuration::config;
use crate::design_product::product;


pub fn get_database_path() -> config::Config {
    let config = match config::load_config() {
        Ok(cfg) => cfg,
        Err(e) => {
            panic!("## Failed to load configuration, Program Exit with Error{}", e);
        }
    };
    config
}

pub fn get_next_product_id(db_path: &str)-> Result<u32>{
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT MAX(id) FROM products")?;
    
    let max_id : Option<u32> = stmt.query_row([], |row| row.get(0))?;
    let next_id = max_id.unwrap_or(0)+1;
    Ok(next_id)
}

pub fn save_to_database(db_path: &str, new_product: &product::Product) -> Result<()> {
    let conn = Connection::open(db_path)?;
    
    conn.execute(
        "CREATE TABLE IF NOT EXISTS products (
             id INTEGER PRIMARY KEY,
             name TEXT NOT NULL,
             description TEXT,
             price REAL NOT NULL,
             quantity INTEGER NOT NULL
         )",
        [],
    )?;

    conn.execute(
        "INSERT INTO products (id, name, description, price, quantity)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            new_product.id,
            new_product.name,
            new_product.description,
            new_product.price,
            new_product.quantity,
        ],
    )?;

    println!("  Product saved to the database.");
    Ok(())
}


pub fn update_product(db_path: &str, updated_product : &product::Product) -> Result<()>{
    let conn = Connection::open(db_path)?;

    conn.execute(
        "UPDATE products
        SET name = ?2, description = ?3, price = ?4, quantity = ?5
        WHERE id = ?1",
        rusqlite::params![
            updated_product.id,
            updated_product.name,
            updated_product.description,
            updated_product.price,
            updated_product.quantity,
        ],
    )?;
    println!("    Product with ID {} updated.", updated_product.id);
    product::product_detail(&updated_product);
    Ok(())
}

pub fn delete_product_from_db(db_path: &str, product_id : u32)-> Result<()>{
    let conn = Connection::open(db_path)?;

    conn.execute(
        "DELETE FROM products WHERE id = ?1",
        rusqlite::params![product_id],
    )?;
    Ok(())
}

pub fn get_all_products(db_path: &str)-> Result<Vec<product::Product>>{
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, name, description, price, quantity FROM products")?;
    let product_iter = stmt.query_map([], |row| {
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

