use std::io;

#[derive(Clone)]
struct Book {
    id: i32,
    name: String,
    author: String,
}

fn main() {
    let mut books: Vec<Book> = Vec::new();

    loop {
        println!("\n--- Book Management (CRUD) ---");
        println!("1. Add Book");
        println!("2. View Books");
        println!("3. Update Book");
        println!("4. Delete Book");
        println!("5. Exit");
        println!("Enter choice:");

        let choice = read_i32();

        match choice {
            1 => add_book(&mut books),
            2 => view_books(&books),
            3 => update_book(&mut books),
            4 => delete_book(&mut books),
            5 => {
                println!("Good bye brother 👋");
                break;
            }
            _ => println!("Invalid choice"),
        }
    }
}

fn add_book(books: &mut Vec<Book>) {
    println!("Book id:");
    let id = read_i32();

    println!("Book name:");
    let name = read_string();

    println!("Author:");
    let author = read_string();

    books.push(Book { id, name, author });
    println!("Book added successfully");
}

fn view_books(books: &Vec<Book>) {
    if books.is_empty() {
        println!("No books available");
        return;
    }

    println!("\nID\tName\tAuthor");
    for b in books {
        println!("{}\t{}\t{}", b.id, b.name, b.author);
    }
}

fn update_book(books: &mut Vec<Book>) {
    println!("Enter book id to update:");
    let id = read_i32();

    for b in books.iter_mut() {
        if b.id == id {
            println!("New book name:");
            b.name = read_string();

            println!("New author:");
            b.author = read_string();

            println!("Book updated");
            return;
        }
    }

    println!("Book not found");
}

fn delete_book(books: &mut Vec<Book>) {
    println!("Enter book id to delete:");
    let id = read_i32();

    let index = books.iter().position(|b| b.id == id);

    match index {
        Some(i) => {
            books.remove(i);
            println!("Book deleted");
        }
        None => println!("Book not found"),
    }
}

fn read_i32() -> i32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().parse().unwrap()
}

fn read_string() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
