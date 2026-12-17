#[macro_export]
macro_rules! list_numbers {
    ($($number:expr),*) => {
        $(
        let number = $number;println!("{}", $number*10)
        )*
    }
}