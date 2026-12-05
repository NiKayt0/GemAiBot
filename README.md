# psapa-bot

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
- Any plain text message is echoed back with an `Echo:` prefix

## Setup

1. Create a bot with [@BotFather](https://t.me/BotFather) on Telegram and get the API token.
2. Set the token as an environment variable:

   ```powershell
   $env:TELOXIDE_TOKEN = "your-token-here"
   $env:GEMINI_API_KEY = "your-gemini-key"   # optional, needed for /ai
   ```

   Get a free Gemini API key at <https://aistudio.google.com> → "Get API key".

   Subscription state is stored in memory — it resets when the bot restarts.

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
git remote add origin https://github.com/<your-username>/psapa-bot.git
git push -u origin main
```
