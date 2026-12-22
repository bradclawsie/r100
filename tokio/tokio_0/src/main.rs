use tokio::task;

#[tokio::main]
async fn main() {
    let h = task::spawn(
        async {
            42
        }  
    );

    let r = h.await.unwrap();
    println!("{}", r);
}
