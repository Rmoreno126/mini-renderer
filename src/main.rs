fn main() {
    println!("Hello, world!");
    let name = "Ricky";
    let renderer_Name = "MiniRenderer";
    let price = 3.5;
    let items = vec![1, 2, 3];

    println!("{name} is learning Rust and will be building a {renderer_Name}!");

    println!("Total: {:.2}", price * 2.0);

    println!("Items: {items:?}");
}
