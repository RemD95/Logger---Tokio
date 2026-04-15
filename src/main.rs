
mod tokio_logger;
use  tokio_logger::AsyncLogger;
use std::time::Instant;

#[tokio::main]
async fn main() {
    let logger = AsyncLogger::new(100);

    let start =Instant::now();
    let num_logs = 10_000;

    println!("Srtaing sendingof log {}...", num_logs);

    for i  in 0..num_logs{
        logger.log(format!("Message number {}", i)).await;
    }

    let duration = start.elapsed();

    println!("log sending total time:{:?}", duration);

    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
}