use teloxide::prelude::*;
use teloxide::types::Me;
use teloxide::utils::command::BotCommands;

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "Available commands:"
)]
enum Command {
    #[command(description = "start the bot")]
    Start,
    #[command(description = "show help")]
    Help,
    #[command(description = "echo back your text")]
    Echo(String),
}

#[tokio::main]
async fn main() {
    let bot = Bot::from_env();

    println!("Starting psapa-bot...");

    let handler = Update::filter_message().endpoint(message_handler);

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

async fn message_handler(bot: Bot, msg: Message, me: Me) -> ResponseResult<()> {
    let Some(text) = msg.text() else {
        return Ok(());
    };

    match BotCommands::parse(text, me.username()) {
        Ok(Command::Start) => {
            bot.send_message(
                msg.chat.id,
                "Hello! I'm psapa-bot. Send me any text and I'll echo it back.\n\
                 Use /help to see available commands.",
            )
            .await?;
        }
        Ok(Command::Help) => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?;
        }
        Ok(Command::Echo(echo)) => {
            bot.send_message(msg.chat.id, format!("You said: {echo}"))
                .await?;
        }
        Err(_) => {
            bot.send_message(msg.chat.id, format!("Echo: {text}"))
                .await?;
        }
    }

    Ok(())
}
