pub struct Product{
    pub id : u32,
    pub name : String,
    pub description : Option<String>,
    pub price : f32,
    pub quantity : u32,
}

pub fn product_detail(product: &Product){
        println!("  =====PRODUCT DETAIL=====");
        println!("  ID          :  {}", product.id);
        println!("  NAME        :  {}", product.name);
        println!("  DESCRIPTION :  {}", product.description.clone().unwrap_or_default());
        println!("  PRICE       :  {}", product.price);
        println!("  QUANTITY    :  {}", product.quantity);
        println!("  ========================");
}

pub fn product_detail_all(product: &Product) {
    println!(
        "| {:<15}|{:<15}|{:<15}|{:<15}|{:<15}",
        product.id,
        product.name,
        product.description.clone().unwrap_or_default(),
        product.price,
        product.quantity
    );
}

