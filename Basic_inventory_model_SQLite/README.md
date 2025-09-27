# Jain Todermal Inventory Management System
The Jain Todermal Inventory Management System is a simple command-line application written in Rust that utilizes an SQLite database for storing and managing product inventory. It provides a straightforward interface for performing basic CRUD (Create, Read, Update, Delete) operations on your product data.

---

## Features
- **Add Products:** Easily add new products to your inventory with details such as name, quantity, and price.

- **Update Products:** Modify existing product information, including updating the quantity or price.

- **Delete Products:** Remove products from the database when they are no longer needed.

- **Find Products:** Search for specific products by name or other attributes.

- **View All Products:** Display a complete list of all products currently in your inventory.

## Prerequisites
Before you can run this project, you need to have the following installed on your system:

- **Rust:** Make sure you have the Rust programming language and Cargo (Rust's package manager) installed. You can install Rust by following the instructions on the official Rust website.

- **SQLite:** The project uses an SQLite database, but you don't need to install a separate server. The Rust rusqlite crate handles the database file directly.

## Getting Started
- Clone the Repository

    Start by cloning this repository to your local machine using the following command:
    ```bash
    git clone https://github.com/your-username/your-repository-name.git
    cd your-repository-name
    ```

- Build and Run
    Use Cargo to build and run the project from the command line:
    ```bash
    cargo run
    ```
The application will start, and you will be presented with a menu to perform various inventory management tasks.

## Project Structure
The project is organized to keep the code clean and manageable:

- src/main.rs: The main entry point of the application pass to first_page.rs
- src/first.rs : This check the user input at landing page.
- src/lib.rs : Contain all the modules
- src/crud_find/: Contains the modules for all the CRUD operations and search.
- configuration/: Contain cofig file which load the config.toml file
- src/db/: Manages the database connection and configuration.
- src/design_product/: Defines the data structure for a product and the user interface.
- src/general_purpose: Contain the utility function which we use again and again.

### Contributing
Contributions are welcome! Feel free to open an issue or submit a pull request if you have suggestions for new features, bug fixes, or improvements.

### License
This project is licensed under the MIT License. See the LICENSE file for details.