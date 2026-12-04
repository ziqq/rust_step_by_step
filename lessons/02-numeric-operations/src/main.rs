fn main() {
    let first_page: i32 = 5;
    let second_page: i32 = 2;
    let pages: i32 = 2;

    let total = first_page + second_page;
    let whole = total / pages;
    let remainder = total % pages;
    let average = total as f64 / pages as f64;
    let first_page_is_larger = first_page > second_page;

    println!("Total: {total}");
    println!("Whole part: {whole}");
    println!("Remainder: {remainder}");
    println!("Average: {average}");
    println!("First page is larger: {first_page_is_larger}");
}
