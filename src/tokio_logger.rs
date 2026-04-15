use tokio::sync::mpsc;

pub struct AsyncLogger{
    tx: mpsc::Sender<String>,
}

impl AsyncLogger {
    pub fn new (buffer_size: usize) -> Self {
        let (tx, mut rx) =mpsc::channel::<String>(buffer_size);

        tokio::spawn(async move{
            while let Some(message) = rx.recv().await{
                println!("[LOG]: {}", message);
            }
            println!("Background Logger is unactive");
        });
        AsyncLogger { tx }
    }

    pub async fn log(&self, msg: String) {
        let _ =self.tx.send(msg).await;
    }
}

