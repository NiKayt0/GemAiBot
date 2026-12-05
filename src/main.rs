use std::sync::OnceLock;

use serde::Deserialize;
use teloxide::payloads::SendMessageSetters;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardButton, InlineKeyboardMarkup, InputPollOption, Me};
use teloxide::utils::command::BotCommands;

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "Available commands:"
)]
enum Command {
    #[command(description = "start the bot")]
    Start,
    #[command(description = "show this help")]
    Help,
    #[command(description = "open the button menu")]
    Menu,
    #[command(description = "random dad joke")]
    Joke,
    #[command(description = "random quote")]
    Quote,
    #[command(description = "random useless fact")]
    Fact,
    #[command(description = "weather in a city, e.g. /weather Kyiv")]
    Weather(String),
    #[command(description = "evaluate an expression, e.g. /calc 2+2*3")]
    Calc(String),
    #[command(description = "translate text, e.g. /translate uk hello world")]
    Translate(String),
    #[command(description = "create a poll: /poll Question? | opt1 | opt2")]
    Poll(String),
    #[command(description = "echo back your text")]
    Echo(String),
}

#[tokio::main]
async fn main() {
    let bot = Bot::from_env();

    println!("Starting psapa-bot...");

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler));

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
        Ok(cmd) => dispatch_command(&bot, msg.chat.id, cmd).await?,
        Err(_) if text.starts_with('/') => {
            bot.send_message(msg.chat.id, "Unknown command. Use /help to see available commands.")
                .await?;
        }
        Err(_) => {
            bot.send_message(msg.chat.id, format!("Echo: {text}")).await?;
        }
    }

    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery) -> ResponseResult<()> {
    bot.answer_callback_query(q.id.clone()).await?;

    let Some(message) = q.regular_message() else {
        return Ok(());
    };

    match q.data.as_deref() {
        Some("joke") => joke(&bot, message.chat.id).await?,
        Some("quote") => quote(&bot, message.chat.id).await?,
        Some("fact") => fact(&bot, message.chat.id).await?,
        Some("help") => help(&bot, message.chat.id).await?,
        Some("menu") => menu(&bot, message.chat.id).await?,
        _ => {}
    }

    Ok(())
}

async fn dispatch_command(bot: &Bot, chat_id: ChatId, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            bot.send_message(
                chat_id,
                "Hello! I'm psapa-bot.\n\
                 Send me any text and I'll echo it back.\n\
                 Use /help to see available commands or /menu for buttons.",
            )
            .await?;
        }
        Command::Help => help(bot, chat_id).await?,
        Command::Menu => menu(bot, chat_id).await?,
        Command::Joke => joke(bot, chat_id).await?,
        Command::Quote => quote(bot, chat_id).await?,
        Command::Fact => fact(bot, chat_id).await?,
        Command::Weather(city) => weather(bot, chat_id, city.trim()).await?,
        Command::Calc(expr) => calc(bot, chat_id, expr.trim()).await?,
        Command::Translate(args) => translate(bot, chat_id, args.trim()).await?,
        Command::Poll(spec) => poll(bot, chat_id, spec.trim()).await?,
        Command::Echo(text) => {
            bot.send_message(chat_id, format!("You said: {text}")).await?;
        }
    }
    Ok(())
}

async fn help(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    bot.send_message(chat_id, Command::descriptions().to_string())
        .await?;
    Ok(())
}

async fn menu(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    let keyboard = InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("Joke", "joke"),
            InlineKeyboardButton::callback("Quote", "quote"),
        ],
        vec![
            InlineKeyboardButton::callback("Fact", "fact"),
            InlineKeyboardButton::callback("Menu", "menu"),
            InlineKeyboardButton::callback("Help", "help"),
        ],
    ]);
    bot.send_message(chat_id, "Choose an action:")
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(reqwest::Client::new)
}

async fn get_json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    let resp = http()
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    resp.json::<T>().await.map_err(|e| e.to_string())
}

async fn get_text(url: &str) -> Result<String, String> {
    let resp = http()
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    resp.text().await.map(|t| t.trim().to_string()).map_err(|e| e.to_string())
}

async fn send_or_error(bot: &Bot, chat_id: ChatId, result: Result<String, String>) {
    let text = match result {
        Ok(text) => text,
        Err(e) => format!("Sorry, something went wrong: {e}"),
    };
    let _ = bot.send_message(chat_id, text).await;
}

async fn joke(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    #[derive(Deserialize)]
    struct Joke {
        joke: String,
    }
    let result = async {
        let resp = http()
            .get("https://icanhazdadjoke.com/")
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        resp.json::<Joke>().await.map(|j| j.joke).map_err(|e| e.to_string())
    }
    .await;
    send_or_error(bot, chat_id, result).await;
    Ok(())
}

async fn quote(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    #[derive(Deserialize)]
    struct Quote {
        q: String,
        a: String,
    }
    let result = get_json::<Vec<Quote>>("https://zenquotes.io/api/random")
        .await
        .map(|mut v| {
            let q = v.remove(0);
            format!("\u{201C}{}\u{201D}\n\u{2014} {}", q.q, q.a)
        });
    send_or_error(bot, chat_id, result).await;
    Ok(())
}

async fn fact(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    #[derive(Deserialize)]
    struct Fact {
        text: String,
    }
    let result = get_json::<Fact>("https://uselessfacts.jsph.pl/api/v2/facts/random?language=en")
        .await
        .map(|f| f.text);
    send_or_error(bot, chat_id, result).await;
    Ok(())
}

async fn weather(bot: &Bot, chat_id: ChatId, city: &str) -> ResponseResult<()> {
    let result = get_text(&format!(
        "https://wttr.in/{}?format=3&lang=uk",
        urlencoding::encode(city)
    ))
    .await;
    send_or_error(bot, chat_id, result).await;
    Ok(())
}

async fn calc(bot: &Bot, chat_id: ChatId, expr: &str) -> ResponseResult<()> {
    if expr.is_empty() {
        bot.send_message(chat_id, "Usage: /calc 2+2*3").await?;
        return Ok(());
    }
    match meval::eval_str(expr) {
        Ok(v) => {
            let formatted = if v.fract() == 0.0 && v.is_finite() {
                format!("{}", v as i64)
            } else {
                format!("{v}")
            };
            bot.send_message(chat_id, format!("{expr} = {formatted}"))
                .await?;
        }
        Err(e) => {
            bot.send_message(chat_id, format!("Cannot evaluate: {e}"))
                .await?;
        }
    }
    Ok(())
}

async fn translate(bot: &Bot, chat_id: ChatId, args: &str) -> ResponseResult<()> {
    let Some((lang, text)) = args.split_once(char::is_whitespace) else {
        bot.send_message(
            chat_id,
            "Usage: /translate <target_lang> <text>\nExample: /translate uk hello world",
        )
        .await?;
        return Ok(());
    };
    let text = text.trim();
    if text.is_empty() {
        bot.send_message(chat_id, "Nothing to translate.").await?;
        return Ok(());
    }

    #[derive(Deserialize)]
    struct Translation {
        #[serde(rename = "translatedText")]
        translated_text: String,
    }
    #[derive(Deserialize)]
    struct TranslationResponse {
        #[serde(rename = "responseData")]
        response_data: Translation,
        #[serde(rename = "responseStatus")]
        response_status: u16,
    }

    let result = get_json::<TranslationResponse>(&format!(
        "https://api.mymemory.translated.net/get?q={}&langpair=Autodetect|{}",
        urlencoding::encode(text),
        urlencoding::encode(&lang.to_lowercase())
    ))
    .await
    .and_then(|d| {
        if d.response_status == 200 {
            Ok(d.response_data.translated_text)
        } else {
            Err("translation service error".to_string())
        }
    });
    send_or_error(bot, chat_id, result).await;
    Ok(())
}

async fn poll(bot: &Bot, chat_id: ChatId, spec: &str) -> ResponseResult<()> {
    let parts: Vec<&str> = spec
        .split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 3 {
        bot.send_message(chat_id, "Usage: /poll Question? | option1 | option2 | ...")
            .await?;
        return Ok(());
    }
    let question = parts[0];
    let options: Vec<InputPollOption> = parts[1..]
        .iter()
        .take(10)
        .map(|s| InputPollOption::new((*s).to_string()))
        .collect();

    bot.send_poll(chat_id, question, options).await?;
    Ok(())
}
