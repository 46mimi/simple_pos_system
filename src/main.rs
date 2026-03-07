use std::io;

use simple_pos_system::models::Product;
use simple_pos_system::models::Inventory;

fn main() {

    println!("Welcome to the Simple POS System!");
    let mut inventory = Inventory::new();

    loop {
        println!("------------------------------");
        println!("Please select an option.");
        println!("1. View Products");
        println!("2. Buy Product");
        println!("3. Exit");
        println!("M. Administrator Menu");

        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read Line");

        match choice.trim() {
            "1" => {
                view_products(&mut inventory);
            }
            "2" => {
                buy_product(&mut inventory);
            }
            "3" => {
                println!("Thank you for using the Simple POS System!");
                break;
            }
            "M" => {
                administrator_menu(&mut inventory);
            }
            _ => {
                println!("Invalid choice. Please try again.");
            }
        }
        
    }
}

fn view_products(inventory: &mut Inventory) {
    inventory.display_products();
}

fn buy_product(inventory: &mut Inventory) {
    let mut input = String::new();

    println!("Enter product name and quantity to buy<name quantity>: ");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read Line");

    let mut parts = input.trim().split_whitespace();

    let name = match parts.next() {
        Some(part) => part.to_string(),
        None => {
            println!("Invalid input. Purchase not completed.");
            return;
        }
    };

    let quantity_str = match parts.next() {
        Some(part) => part.to_string(),
        None => {
            println!("Invalid input. Purchase not completed.");
            return;
        }
    };

    let quantity: u32 = match quantity_str.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid quantity. Purchase not completed.");
            return;
        }
    };

    inventory.buy_product(&name, quantity);
}

fn administrator_menu(inventory: &mut Inventory) {    
    loop {
        println!("------------------------------");
        println!("Administrator Menu");
        println!("1. Add Product");
        println!("2. Eliminate Product");
        println!("3. Modify Product");
        println!("4. View Products");
        println!("5. Exit");
    
        let mut choice = String::new();
    
        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read Line");
    
        match choice.trim() {
            "1" => {
                add_function(inventory);
            }
            "2" => {
                eliminate_function(inventory);
            }
            "3" => {
                modify_product(inventory); 
            }
            "4" => {
                view_products(inventory);
            }
            "5" => {
                println!("Exiting Administrator Menu.");
                return;
            }
            _ => {
                println!("Invalid choice. Please try again.");
            }
        }
    }
}

fn add_function(inventory: &mut Inventory) {
    let mut input = String::new();

    println!("Enter product info<name price quantity>: ");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read Line");

    let mut parts = input.trim().split_whitespace();

    let name = match parts.next() {
        Some(part) => part.to_string(),
        None => {
            println!("Invalid input. Product not added.");
            return;
        }
    };

    let price = match parts.next() {
        Some(part) => part.to_string(),
        None => {
            println!("Invalid input. Product not added.");
            return;
        }
    };

    let quantity = match parts.next() {
        Some(part) => part.to_string(),
        None => {
            println!("Invalid input. Product not added.");
            return;
        }
    };

    let price: u32 = match price.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid price. Product not added.");
            return;
        }
    };

    let quantity: u32 = match quantity.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid quantity. Product not added.");
            return;
        }
    };

    let product = Product::new(name, price, quantity);
    inventory.add_product(product);
}

fn eliminate_function(inventory: &mut Inventory) {
    let mut name = String::new();

    println!("Enter product name to eliminate: ");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read Line");

    
    inventory.eliminate_product(name.trim());
}

fn modify_product(inventory: &mut Inventory) {
    let mut name = String::new();
    
    println!("Enter product name to modify: ");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read Line");

    match inventory.find_product_mut(name.trim()) {
        Some(product) => {
            println!("Product found: {}", product.name());
            println!("Enter new price: ");
            let mut price = String::new();
            io::stdin()
                .read_line(&mut price)
                .expect("Failed to read Line");
            
            let price: u32 = match price.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid price. Product not modified.");
                    return;
                }
            };

            println!("Enter new quantity: ");
            let mut quantity = String::new();
            io::stdin()
                .read_line(&mut quantity)
                .expect("Failed to read Line");
            
            let quantity: u32 = match quantity.trim().parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid quantity. Product not modified.");
                    return;
                }
            };

            product.modify_price(price);
            product.modify_quantity(quantity);
        }
        None => println!("Product not found: {}", name.trim()),
    }
}
