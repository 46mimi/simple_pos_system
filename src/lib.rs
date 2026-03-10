pub use crate::models::{Product, Inventory};

pub mod models {

    pub enum Status {
        InStock(()),
        OutOfStock(String),
    }

    use Status::{InStock, OutOfStock};
    
    pub struct Product {
        name: String,
        price: u32,
        quantity: u32,
    }
    
    impl Product {
        pub fn new (name: String, price: u32, quantity: u32) -> Self {
            Product {
                name,
                price,
                quantity,
            }
        }
    
        pub fn name(&self) -> &str {
            &self.name
        }
    
        pub fn price(&self) -> u32 {
            self.price
        }
    
        pub fn quantity(&self) -> u32 {
            self.quantity
        }
    
        pub fn display(&self) {
            println!(
                "Product: {}, Price: {}, Quantity: {}",
                 self.name, self.price, self.quantity);
        }
    
        pub fn buy(&mut self, amount: u32) -> Status {
            if amount > self.quantity {
                OutOfStock(String::from("Not enough stock available"))
            } else {
                self.quantity -= amount;
                InStock(())
            }
        }
    
        pub fn modify_name(&mut self, new_name: String) {
            self.name = new_name;
        }
    
        pub fn modify_price(&mut self, new_price: u32) {
            self.price = new_price;
        }
    
        pub fn modify_quantity(&mut self, new_quantity: u32) {
            self.quantity = new_quantity;
        }
    }
    
    pub struct Inventory {
        items: Vec<Product>,
    }
    
    impl Inventory {
        pub fn new() -> Self {
            Inventory {
                items: Vec::new(),
            }
        }
    
        pub fn add_product(&mut self, product: Product) {
            match self.find_product_mut(&product.name()) {
                Some(item) => {
                    println!("Product already exists. Updating quantity.");
                    item.modify_quantity(item.quantity() + product.quantity());
                }
                None => {
                    println!("Adding new product: {}", product.name());
                    self.items.push(product);
                }
            }
        }
    
        pub fn eliminate_product(&mut self, product_name: &str) {
            match self.find_product(product_name) {
                Some(item) => {
                    println!("Eliminating product: {}", item.name());
                    self.items.retain(|p| p.name() != product_name);
                }
                None => println!("Product not found: {}", product_name),
            }
        }
    
        pub fn buy_product(&mut self, product_name: &str, amount: u32) {
            match self.find_product_mut(product_name) {
                Some(item) => match item.buy(amount) {
                    InStock(()) => println!("Purchased {} of {}", amount, item.name()),
                    OutOfStock(msg) => println!("Cannot purchase {} of {}: {}", amount, item.name(), msg),
                },
                None => println!("Product not found: {}", product_name),
            }
        }
    
        pub fn find_product(&self, product_name: &str) -> Option<&Product> {
            for item in &self.items {
                if item.name() == product_name {
                    return Some(item);
                }
            }
            None
        }
    
        pub fn find_product_mut(&mut self, product_name: &str) -> Option<&mut Product> {
            for item in &mut self.items {
                if item.name() == product_name {
                    return Some(item);
                }
            }
            None
        }
    
        pub fn display_products(&self) {
            for item in &self.items {
                item.display();
            }
        }
    }

}