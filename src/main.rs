mod i18n;

use std::sync::OnceLock;

use serde::Deserialize;
use teloxide::payloads::SendInvoiceSetters;
use teloxide::payloads::SendMessageSetters;
use teloxide::prelude::*;
use teloxide::types::{
    ChatAction, ChatId, InlineKeyboardButton, InlineKeyboardMarkup, InlineQueryResultArticle,
    InputMessageContent, InputMessageContentText, InputPollOption, KeyboardButton, KeyboardMarkup,
    LabeledPrice, Me, UserId,
};
use teloxide::utils::command::BotCommands;

const SUB_PRICE_STARS: u32 = 100;
const SUB_DAYS: i64 = 30;
const SUB_PAYLOAD: &str = "ai_subscription_30d";
const GEMINI_MODEL: &str = "gemini-3.5-flash";
const BOT_URL: &str = "https://t.me/hyper5fe6s4e_bot";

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
    #[command(description = "set interface language: /lang uk")]
    Lang(String),
    #[command(description = "buy AI subscription (Telegram Stars)")]
    Subscribe,
    #[command(description = "ask the AI a question (subscription required)")]
    Ai(String),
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
    #[command(description = "show your Telegram user ID")]
    MyId,
    #[command(description = "grant AI subscription (admin): reply /grant [days] or /grant <id> [days]")]
    Grant(String),
    #[command(description = "show/hide command keyboard")]
    Keyboard,
    #[command(description = "hide the command keyboard")]
    Hide,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let bot = Bot::from_env();

    println!("Starting GemAibot...");

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_channel_post().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler))
        .branch(Update::filter_pre_checkout_query().endpoint(pre_checkout_handler))
        .branch(Update::filter_inline_query().endpoint(inline_handler));

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

async fn message_handler(bot: Bot, msg: Message, me: Me) -> ResponseResult<()> {
    let chat_id = msg.chat.id;
    let user_id = msg.from.as_ref().map(|u| u.id.0).unwrap_or(0);
    let reply_uid = msg
        .reply_to_message()
        .and_then(|m| m.from.as_ref())
        .map(|u| u.id.0);

    if let Some(payment) = msg.successful_payment() {
        if payment.invoice_payload == SUB_PAYLOAD {
            i18n::activate_sub(user_id, SUB_DAYS * 86400);
            bot.send_message(chat_id, i18n::tr(user_id, "subscribed"))
                .await?;
        }
        return Ok(());
    }

    let Some(text) = msg.text() else {
        return Ok(());
    };

    match BotCommands::parse(text, me.username()) {
        Ok(cmd) => dispatch_command(&bot, chat_id, user_id, reply_uid, cmd).await?,
        Err(_) if text.starts_with('/') => {
            bot.send_message(chat_id, i18n::tr(user_id, "unknown_command"))
                .await?;
        }
        Err(_) if msg.chat.is_private() => {
            if let Some(cmd) = label_command(user_id, text) {
                dispatch_command(&bot, chat_id, user_id, reply_uid, cmd).await?;
            } else {
                bot.send_message(chat_id, i18n::tr(user_id, "echo_fmt").replace("{}", &text))
                    .await?;
            }
        }
        Err(_) => {}
    }

    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery) -> ResponseResult<()> {
    bot.answer_callback_query(q.id.clone()).await?;

    let Some(message) = q.regular_message() else {
        return Ok(());
    };
    let chat_id = message.chat.id;
    let user_id = q.from.id.0;

    match q.data.as_deref() {
        Some("joke") => joke(&bot, chat_id, user_id).await?,
        Some("quote") => quote(&bot, chat_id, user_id).await?,
        Some("fact") => fact(&bot, chat_id, user_id).await?,
        Some("help") => help(&bot, chat_id, user_id).await?,
        Some("menu") => menu(&bot, chat_id, user_id).await?,
        Some("subscribe") => subscribe(&bot, chat_id, user_id).await?,
        _ => {}
    }

    Ok(())
}

async fn pre_checkout_handler(bot: Bot, q: PreCheckoutQuery) -> ResponseResult<()> {
    bot.answer_pre_checkout_query(q.id, true).await?;
    Ok(())
}

async fn inline_handler(bot: Bot, q: InlineQuery) -> ResponseResult<()> {
    let uid = q.from.id.0;
    let lang = i18n::user_lang(uid);
    let usage = || i18n::tr(uid, "inline_usage").replace("{url}", BOT_URL);
    let query = q.query.trim();
    let mut parts = query.splitn(2, char::is_whitespace);
    let head = parts.next().unwrap_or("");
    let arg = parts.next().unwrap_or("").trim();

    let result: Result<String, String> = match head {
        "" => Ok(usage()),
        "joke" => fetch_joke().await,
        "quote" => fetch_quote().await,
        "fact" => fetch_fact().await,
        "weather" => {
            if arg.is_empty() {
                Ok(usage())
            } else {
                fetch_weather(arg, &lang).await
            }
        }
        "calc" => {
            if arg.is_empty() {
                Ok(usage())
            } else {
                eval_expr(arg)
            }
        }
        "translate" => match arg.split_once(char::is_whitespace) {
            Some((l, text)) if !text.trim().is_empty() => fetch_translate(l, text.trim()).await,
            _ => Ok(usage()),
        },
        _ => Ok(usage()),
    };

    let result = match (head, result) {
        ("joke" | "quote" | "fact", Ok(t)) => Ok(localize_content(uid, t).await),
        (_, r) => r,
    };

    let body = match result {
        Ok(text) => text,
        Err(e) => i18n::tr(uid, "inline_error").replace("{}", &e),
    };
    let title: String = body.chars().take(60).collect();
    let article = InlineQueryResultArticle::new(
        "result",
        title,
        InputMessageContent::Text(InputMessageContentText::new(body)),
    );

    bot.answer_inline_query(q.id, vec![article.into()]).await?;
    Ok(())
}

fn label_command(user_id: u64, text: &str) -> Option<Command> {
    let t = |k: &str| i18n::tr(user_id, k);
    Some(match text {
        _ if text == t("btn_joke") => Command::Joke,
        _ if text == t("btn_quote") => Command::Quote,
        _ if text == t("btn_fact") => Command::Fact,
        _ if text == t("btn_weather") => Command::Weather(String::new()),
        _ if text == t("btn_calc") => Command::Calc(String::new()),
        _ if text == t("btn_translate") => Command::Translate(String::new()),
        _ if text == t("btn_ai") => Command::Ai(String::new()),
        _ if text == t("btn_menu") => Command::Menu,
        _ if text == t("btn_help") => Command::Help,
        _ if text == t("btn_hide") => Command::Hide,
        _ => return None,
    })
}

async fn dispatch_command(
    bot: &Bot,
    chat_id: ChatId,
    user_id: u64,
    reply_uid: Option<u64>,
    cmd: Command,
) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            bot.send_message(chat_id, i18n::tr(user_id, "greeting"))
                .reply_markup(action_keyboard(user_id))
                .await?;
        }
        Command::Help => help(bot, chat_id, user_id).await?,
        Command::Menu => menu(bot, chat_id, user_id).await?,
        Command::Lang(arg) => lang(bot, chat_id, user_id, arg.trim()).await?,
        Command::Subscribe => subscribe(bot, chat_id, user_id).await?,
        Command::Ai(prompt) => ai(bot, chat_id, user_id, prompt.trim()).await?,
        Command::Joke => joke(bot, chat_id, user_id).await?,
        Command::Quote => quote(bot, chat_id, user_id).await?,
        Command::Fact => fact(bot, chat_id, user_id).await?,
        Command::Weather(city) => weather(bot, chat_id, user_id, city.trim()).await?,
        Command::Calc(expr) => calc(bot, chat_id, user_id, expr.trim()).await?,
        Command::Translate(args) => translate(bot, chat_id, user_id, args.trim()).await?,
        Command::Poll(spec) => poll(bot, chat_id, user_id, spec.trim()).await?,
        Command::Echo(text) => {
            bot.send_message(chat_id, i18n::tr(user_id, "you_said_fmt").replace("{}", &text))
                .await?;
        }
        Command::MyId => {
            bot.send_message(chat_id, i18n::tr(user_id, "myid_fmt").replace("{}", &user_id.to_string()))
                .await?;
        }
        Command::Grant(arg) => grant(bot, chat_id, user_id, reply_uid, arg.trim()).await?,
        Command::Keyboard => show_keyboard(bot, chat_id, user_id).await?,
        Command::Hide => hide_keyboard(bot, chat_id, user_id).await?,
    }
    Ok(())
}

fn admins() -> &'static std::collections::HashSet<u64> {
    static SET: OnceLock<std::collections::HashSet<u64>> = OnceLock::new();
    SET.get_or_init(|| {
        std::env::var("ADMIN_IDS")
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| s.trim().parse::<u64>().ok())
            .collect()
    })
}

fn is_admin(user_id: u64) -> bool {
    admins().contains(&user_id)
}

async fn grant(
    bot: &Bot,
    chat_id: ChatId,
    admin_id: u64,
    reply_uid: Option<u64>,
    arg: &str,
) -> ResponseResult<()> {
    if !is_admin(admin_id) {
        bot.send_message(chat_id, i18n::tr(admin_id, "not_admin")).await?;
        return Ok(());
    }

    let mut tokens = arg.split_whitespace();
    let first = tokens.next();
    let (target, days_token) = match first {
        Some(tok) if tok.parse::<u64>().is_ok() => (tok.parse::<u64>().unwrap(), tokens.next()),
        _ => match reply_uid {
            Some(uid) => (uid, first),
            None => {
                bot.send_message(chat_id, i18n::tr(admin_id, "grant_usage"))
                    .await?;
                return Ok(());
            }
        },
    };
    let days: i64 = days_token.and_then(|d| d.parse().ok()).unwrap_or(SUB_DAYS);

    i18n::activate_sub(target, days * 86400);

    bot.send_message(
        chat_id,
        i18n::tr(admin_id, "grant_done_fmt")
            .replacen("{}", &days.to_string(), 1)
            .replacen("{}", &target.to_string(), 1),
    )
    .await?;

    let _ = bot
        .send_message(
            UserId(target),
            i18n::tr(target, "grant_notify_fmt").replace("{}", &days.to_string()),
        )
        .await;

    Ok(())
}

async fn help(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    bot.send_message(chat_id, i18n::tr(user_id, "help_text"))
        .await?;
    Ok(())
}

fn btn(user_id: u64, key: &str) -> String {
    i18n::tr(user_id, key).to_string()
}

fn menu_keyboard(user_id: u64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback(btn(user_id, "btn_joke"), "joke"),
            InlineKeyboardButton::callback(btn(user_id, "btn_quote"), "quote"),
        ],
        vec![
            InlineKeyboardButton::callback(btn(user_id, "btn_fact"), "fact"),
            InlineKeyboardButton::callback(btn(user_id, "btn_menu"), "menu"),
        ],
        vec![
            InlineKeyboardButton::callback(btn(user_id, "btn_help"), "help"),
            InlineKeyboardButton::callback(btn(user_id, "btn_subscribe"), "subscribe"),
        ],
    ])
}

fn share_row(user_id: u64) -> Vec<InlineKeyboardButton> {
    let url = reqwest::Url::parse(BOT_URL).expect("valid bot URL");
    vec![
        InlineKeyboardButton::url(btn(user_id, "btn_share_bot"), url),
        InlineKeyboardButton::switch_inline_query(btn(user_id, "btn_share_joke"), "joke"),
    ]
}

fn action_keyboard(user_id: u64) -> InlineKeyboardMarkup {
    let mut keyboard = menu_keyboard(user_id);
    keyboard.inline_keyboard.push(share_row(user_id));
    keyboard
}

fn command_keyboard(user_id: u64) -> KeyboardMarkup {
    KeyboardMarkup::new(vec![
        vec![
            KeyboardButton::new(btn(user_id, "btn_joke")),
            KeyboardButton::new(btn(user_id, "btn_quote")),
            KeyboardButton::new(btn(user_id, "btn_fact")),
        ],
        vec![
            KeyboardButton::new(btn(user_id, "btn_weather")),
            KeyboardButton::new(btn(user_id, "btn_calc")),
            KeyboardButton::new(btn(user_id, "btn_translate")),
        ],
        vec![
            KeyboardButton::new(btn(user_id, "btn_ai")),
            KeyboardButton::new(btn(user_id, "btn_menu")),
            KeyboardButton::new(btn(user_id, "btn_help")),
        ],
        vec![KeyboardButton::new(btn(user_id, "btn_hide"))],
    ])
    .resize_keyboard()
    .input_field_placeholder(i18n::tr(user_id, "keyboard_hint"))
}

async fn menu(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    let keyboard = action_keyboard(user_id);
    bot.send_message(chat_id, i18n::tr(user_id, "menu_title"))
        .reply_markup(keyboard)
        .await?;
    Ok(())
}

async fn lang(bot: &Bot, chat_id: ChatId, user_id: u64, arg: &str) -> ResponseResult<()> {
    if arg.is_empty() {
        bot.send_message(
            chat_id,
            format!("{}\n{}", i18n::tr(user_id, "lang_prompt"), i18n::languages_list()),
        )
        .await?;
        return Ok(());
    }
    if i18n::is_valid(arg) {
        i18n::set_user_lang(user_id, arg);
        bot.send_message(
            chat_id,
            i18n::tr(user_id, "lang_set_fmt").replace("{}", i18n::language_name(arg)),
        )
        .await?;
    } else {
        bot.send_message(
            chat_id,
            format!(
                "{}\n{}",
                i18n::tr(user_id, "lang_unknown"),
                i18n::languages_list()
            ),
        )
        .await?;
    }
    Ok(())
}

async fn subscribe(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    if i18n::sub_active(user_id) {
        bot.send_message(
            chat_id,
            i18n::tr(user_id, "sub_active_fmt").replace("{}", &i18n::sub_days_left(user_id).to_string()),
        )
        .await?;
        return Ok(());
    }

    bot.send_invoice(
        chat_id,
        i18n::tr(user_id, "invoice_title"),
        i18n::tr(user_id, "invoice_desc"),
        SUB_PAYLOAD,
        "XTR",
        vec![LabeledPrice::new(
            i18n::tr(user_id, "price_label"),
            SUB_PRICE_STARS,
        )],
    )
    .provider_token("")
    .await?;
    Ok(())
}

async fn ai(bot: &Bot, chat_id: ChatId, user_id: u64, prompt: &str) -> ResponseResult<()> {
    if prompt.is_empty() {
        bot.send_message(chat_id, i18n::tr(user_id, "ai_usage")).await?;
        return Ok(());
    }
    if !i18n::sub_active(user_id) {
        bot.send_message(
            chat_id,
            format!(
                "{}\n{}",
                i18n::tr(user_id, "ai_need_sub"),
                i18n::tr(user_id, "subscribe_offer")
                    .replacen("{}", &SUB_PRICE_STARS.to_string(), 1)
                    .replacen("{}", &SUB_DAYS.to_string(), 1)
            ),
        )
        .await?;
        return Ok(());
    }

    let groq_key = std::env::var("GROQ_API_KEY").ok().filter(|k| !k.is_empty());
    let gemini_key = std::env::var("GEMINI_API_KEY").ok().filter(|k| !k.is_empty());
    if groq_key.is_none() && gemini_key.is_none() {
        bot.send_message(chat_id, i18n::tr(user_id, "ai_not_configured"))
            .await?;
        return Ok(());
    }

    let _ = bot.send_chat_action(chat_id, ChatAction::Typing).await;

    let lang_name = i18n::language_name(&i18n::user_lang(user_id));
    let system = format!("You are a helpful assistant. Always answer in {lang_name}.");

    let result: Result<String, String> = if let Some(key) = groq_key {
        ask_groq(&key, &system, prompt).await
    } else {
        ask_gemini(&gemini_key.unwrap(), &system, prompt).await
    };

    match result {
        Ok(text) => {
            bot.send_message(chat_id, text)
                .reply_markup(action_keyboard(user_id))
                .await?;
        }
        Err(e) => {
            bot.send_message(
                chat_id,
                i18n::tr(user_id, "ai_error").replace("{}", &e),
            )
            .await?;
        }
    }
    Ok(())
}

async fn ask_groq(api_key: &str, system: &str, prompt: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "model": "llama-3.3-70b-versatile",
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": prompt}
        ]
    });
    let resp = http()
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    v.pointer("/choices/0/message/content")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "empty AI response".to_string())
}

async fn ask_gemini(api_key: &str, system: &str, prompt: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "systemInstruction": {
            "parts": [{"text": system}]
        },
        "contents": [{"role": "user", "parts": [{"text": prompt}]}]
    });
    let resp = http()
        .post(format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{GEMINI_MODEL}:generateContent?key={api_key}"
        ))
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    v.pointer("/candidates/0/content/parts/0/text")
        .and_then(|t| t.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "empty AI response".to_string())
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
    resp.text()
        .await
        .map(|t| t.trim().to_string())
        .map_err(|e| e.to_string())
}

async fn send_or_error(bot: &Bot, chat_id: ChatId, user_id: u64, result: Result<String, String>) {
    let text = match result {
        Ok(text) => text,
        Err(e) => i18n::tr(user_id, "generic_error").replace("{}", &e),
    };
    let _ = bot
        .send_message(chat_id, text)
        .reply_markup(action_keyboard(user_id))
        .await;
}

async fn fetch_joke() -> Result<String, String> {
    #[derive(Deserialize)]
    struct Joke {
        joke: String,
    }
    let resp = http()
        .get("https://icanhazdadjoke.com/")
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    resp.json::<Joke>()
        .await
        .map(|j| j.joke)
        .map_err(|e| e.to_string())
}

async fn localize_content(user_id: u64, text: String) -> String {
    let lang = i18n::user_lang(user_id);
    if lang == "en" || text.is_empty() {
        return text;
    }
    fetch_translate(&lang, &text).await.unwrap_or(text)
}

async fn joke(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    let result = fetch_joke().await.map(|t| t);
    let result = match result {
        Ok(t) => Ok(localize_content(user_id, t).await),
        Err(e) => Err(e),
    };
    send_or_error(bot, chat_id, user_id, result).await;
    Ok(())
}

async fn fetch_quote() -> Result<String, String> {
    #[derive(Deserialize)]
    struct Quote {
        q: String,
        a: String,
    }
    get_json::<Vec<Quote>>("https://zenquotes.io/api/random")
        .await
        .map(|mut v| {
            let q = v.remove(0);
            format!("\u{201C}{}\u{201D}\n\u{2014} {}", q.q, q.a)
        })
}

async fn quote(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    let result = match fetch_quote().await {
        Ok(t) => Ok(localize_content(user_id, t).await),
        Err(e) => Err(e),
    };
    send_or_error(bot, chat_id, user_id, result).await;
    Ok(())
}

async fn fetch_fact() -> Result<String, String> {
    #[derive(Deserialize)]
    struct Fact {
        text: String,
    }
    get_json::<Fact>("https://uselessfacts.jsph.pl/api/v2/facts/random?language=en")
        .await
        .map(|f| f.text)
}

async fn fact(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    let result = match fetch_fact().await {
        Ok(t) => Ok(localize_content(user_id, t).await),
        Err(e) => Err(e),
    };
    send_or_error(bot, chat_id, user_id, result).await;
    Ok(())
}

async fn fetch_weather(city: &str, lang: &str) -> Result<String, String> {
    get_text(&format!(
        "https://wttr.in/{}?format=3&lang={}",
        urlencoding::encode(city),
        urlencoding::encode(lang)
    ))
    .await
}

async fn weather(bot: &Bot, chat_id: ChatId, user_id: u64, city: &str) -> ResponseResult<()> {
    if city.is_empty() {
        bot.send_message(chat_id, i18n::tr(user_id, "usage_weather"))
            .await?;
        return Ok(());
    }
    send_or_error(
        bot,
        chat_id,
        user_id,
        fetch_weather(city, &i18n::user_lang(user_id)).await,
    )
    .await;
    Ok(())
}

fn eval_expr(expr: &str) -> Result<String, String> {
    match meval::eval_str(expr) {
        Ok(v) => {
            let formatted = if v.fract() == 0.0 && v.is_finite() {
                format!("{}", v as i64)
            } else {
                format!("{v}")
            };
            Ok(format!("{expr} = {formatted}"))
        }
        Err(e) => Err(e.to_string()),
    }
}

async fn calc(bot: &Bot, chat_id: ChatId, user_id: u64, expr: &str) -> ResponseResult<()> {
    if expr.is_empty() {
        bot.send_message(chat_id, i18n::tr(user_id, "usage_calc")).await?;
        return Ok(());
    }
    match eval_expr(expr) {
        Ok(text) => {
            bot.send_message(chat_id, text).await?;
        }
        Err(e) => {
            bot.send_message(
                chat_id,
                i18n::tr(user_id, "cannot_evaluate").replace("{}", &e),
            )
            .await?;
        }
    }
    Ok(())
}

async fn fetch_translate(target_lang: &str, text: &str) -> Result<String, String> {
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

    get_json::<TranslationResponse>(&format!(
        "https://api.mymemory.translated.net/get?q={}&langpair=Autodetect|{}",
        urlencoding::encode(text),
        urlencoding::encode(&target_lang.to_lowercase())
    ))
    .await
    .and_then(|d| {
        if d.response_status == 200 {
            Ok(d.response_data.translated_text)
        } else {
            Err("translation service error".to_string())
        }
    })
}

async fn translate(
    bot: &Bot,
    chat_id: ChatId,
    user_id: u64,
    args: &str,
) -> ResponseResult<()> {
    let Some((lang, text)) = args.split_once(char::is_whitespace) else {
        bot.send_message(chat_id, i18n::tr(user_id, "usage_translate"))
            .await?;
        return Ok(());
    };
    let text = text.trim();
    if text.is_empty() {
        bot.send_message(chat_id, i18n::tr(user_id, "nothing_translate"))
            .await?;
        return Ok(());
    }
    send_or_error(
        bot,
        chat_id,
        user_id,
        fetch_translate(lang, text).await,
    )
    .await;
    Ok(())
}

async fn poll(bot: &Bot, chat_id: ChatId, user_id: u64, spec: &str) -> ResponseResult<()> {
    let parts: Vec<&str> = spec
        .split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 3 {
        bot.send_message(chat_id, i18n::tr(user_id, "poll_usage"))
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

async fn show_keyboard(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    bot.send_message(chat_id, i18n::tr(user_id, "kb_shown"))
        .reply_markup(command_keyboard(user_id))
        .await?;
    Ok(())
}

async fn hide_keyboard(bot: &Bot, chat_id: ChatId, user_id: u64) -> ResponseResult<()> {
    let empty: Vec<Vec<KeyboardButton>> = vec![];
    bot.send_message(chat_id, i18n::tr(user_id, "kb_hidden"))
        .reply_markup(KeyboardMarkup::new(empty))
        .await?;
    Ok(())
}
