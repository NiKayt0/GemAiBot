# GemAibot

[Open GemAibot in Telegram](https://t.me/hyper5fe6s4e_bot)

Telegram bot written in Rust using [teloxide](https://github.com/teloxide/teloxide).

## Commands

- `/start` — greet the bot
- `/help` — show available commands
- `/menu` — inline button menu (joke, quote, fact, help, subscribe)
- `/lang [code]` — show or set interface language (`en`, `uk`, `de`, `pl`, `es`, `fr`, `ru`, `tr`)
- `/subscribe` — buy AI subscription for Telegram Stars (100 ⭐ / 30 days)
- `/ai <question>` — ask the AI (requires active subscription)
- `/joke` — random dad joke
- `/quote` — random quote
- `/fact` — random useless fact
- `/weather <city>` — current weather (e.g. `/weather Kyiv`)
- `/calc <expr>` — evaluate an expression (e.g. `/calc 2+2*3`)
- `/translate <lang> <text>` — translate text (e.g. `/translate uk hello world`)
- `/poll <question> | <opt1> | <opt2> | ...` — create a poll
- `/echo <text>` — echo your text back
- Any plain text message is echoed back with an `Echo:` prefix (private chats only)

Works in private chats, groups and channels (as admin). Inline mode: type
`@hyper5fe6s4e_bot joke`, `@hyper5fe6s4e_bot weather Kyiv`, `@hyper5fe6s4e_bot calc 2+2`
etc. in any chat (requires inline mode enabled via @BotFather `/setinline`).

## Setup

1. Create a bot with [@BotFather](https://t.me/BotFather) on Telegram and get the API token.
2. Copy `.env.example` to `.env` and fill in the values:

   ```powershell
   Copy-Item .env.example .env
   ```

   | Variable | Description |
   |---|---|
   | `TELOXIDE_TOKEN` | Bot token from BotFather (required) |
   | `GEMINI_API_KEY` | Gemini API key for `/ai` (get free at <https://aistudio.google.com>) |
   | `ADMIN_IDS` | Comma-separated Telegram user IDs allowed to use `/grant` |
   | `DATABASE_PATH` | Optional SQLite path (default `gemai-bot.db`) |

3. Build and run:

   ```powershell
   cargo run
   ```

User languages and subscriptions are persisted in SQLite (`gemai-bot.db`, gitignored).

3. Build and run:

   ```powershell
   cargo run
   ```

## GitHub

```powershell
git init
git add .
git commit -m "Initial commit"
git branch -M main
git remote add origin https://github.com/<your-username>/gemai-bot.git
git push -u origin main
```
