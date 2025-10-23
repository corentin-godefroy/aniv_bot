mod handler;
mod connect;
use crate::connect::connect_bot;

#[tokio::main(flavor= "multi_thread")]
async fn main() {
    connect_bot().await;
}