mod comments;
mod formatted;
mod debugger;

#[derive(Debug)]
struct Person {
    name: String,
    age: u16
}

fn main () {
    comments::comments();
    formatted::formatted();
    debugger::debugger();

    let person = Person {
        name: String::from("Alice"),
        age: 25
    };

    print!("{}", person.name.trim());
}