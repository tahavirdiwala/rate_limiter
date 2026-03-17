use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};

async fn handle_request(id: u32) {
    println!("Start request {}", id);

    sleep(Duration::from_secs(2)).await;

    println!("Finish request {}", id);
}

#[tokio::main]
async fn main() {
    let semaphore = Arc::new(Semaphore::new(3));

    for i in 0..10 {
        let permit = semaphore.clone().acquire_owned().await.unwrap();

        tokio::spawn(async move {
            let _permit = permit;

            handle_request(i).await;
        });
    }

    sleep(Duration::from_secs(10)).await;
}