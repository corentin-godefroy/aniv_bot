#[allow(unused_imports)]
use std::collections::VecDeque;
#[allow(unused_imports)]
use tokio::sync::Mutex as Mut;
#[allow(unused_imports)]
use std::time::Duration;
#[allow(unused_imports)]
use std::sync::{Arc, Mutex};
use std::{env};
use serenity::all::GatewayIntents;
use serenity::client::ClientBuilder;
use crate::handler::Handler;

pub async fn connect_bot() {
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = ClientBuilder::new(token, intents)
        .event_handler(Handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}