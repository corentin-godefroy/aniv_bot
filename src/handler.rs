use serenity::all::{Context, CreateMessage, Ready};
use serenity::prelude::{EventHandler};
use serenity::http::CacheHttp;
use serenity::async_trait;

pub struct Handler;
#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);

        let guilds = _ctx.http.get_guilds(None, None).await.unwrap();
        
        let filter: Vec<u64> = vec![]; //Filter to exclude one or many people of the bulk messaging.
        
        for guild in guilds {
            let members = _ctx.http.get_guild_members(guild.id, None, None).await.unwrap();
            for member in members {
                let name = member.nick.unwrap_or(member.user.name.clone());
                let id = member.user.id.get();
                if !filter.contains(&(member.user.id.get())) {
                    let _ = member.user.direct_message(
                        _ctx.http(),
                        CreateMessage::new()
                            .content(
                                "Message to send to everyone"
                            )
                    ).await;
                    println!("Message sent to {name}: {id}")
                }
            }
        }
    }
}