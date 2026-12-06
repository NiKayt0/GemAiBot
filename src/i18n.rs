use rusqlite::{params, Connection};
use std::sync::{Mutex, OnceLock};

pub const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("uk", "Українська"),
    ("de", "Deutsch"),
    ("pl", "Polski"),
    ("es", "Español"),
    ("fr", "Français"),
    ("ru", "Русский"),
    ("tr", "Türkçe"),
];

pub fn is_valid(code: &str) -> bool {
    LANGUAGES.iter().any(|(c, _)| *c == code)
}

pub fn language_name(code: &str) -> &'static str {
    LANGUAGES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| *n)
        .unwrap_or("English")
}

pub fn languages_list() -> String {
    LANGUAGES
        .iter()
        .map(|(c, n)| format!("{c} — {n}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn db() -> &'static Mutex<Connection> {
    static DB: OnceLock<Mutex<Connection>> = OnceLock::new();
    DB.get_or_init(|| {
        let path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "gemai-bot.db".to_string());
        let conn = Connection::open(&path).expect("cannot open database");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_prefs(
                user_id INTEGER PRIMARY KEY,
                lang TEXT NOT NULL DEFAULT 'en'
             );
             CREATE TABLE IF NOT EXISTS subscriptions(
                user_id INTEGER PRIMARY KEY,
                expiry INTEGER NOT NULL
             );",
        )
        .expect("cannot initialize database");
        Mutex::new(conn)
    })
}

pub fn user_lang(user_id: u64) -> String {
    db().lock().unwrap().query_row(
        "SELECT lang FROM user_prefs WHERE user_id = ?1",
        params![user_id as i64],
        |r| r.get(0),
    ).unwrap_or_else(|_| "en".to_string())
}

pub fn set_user_lang(user_id: u64, lang: &str) {
    let _ = db().lock().unwrap().execute(
        "INSERT INTO user_prefs (user_id, lang) VALUES (?1, ?2)
         ON CONFLICT(user_id) DO UPDATE SET lang = excluded.lang",
        params![user_id as i64, lang],
    );
}

pub fn sub_expiry(user_id: u64) -> Option<i64> {
    db().lock().unwrap().query_row(
        "SELECT expiry FROM subscriptions WHERE user_id = ?1",
        params![user_id as i64],
        |r| r.get(0),
    ).ok()
}

pub fn activate_sub(user_id: u64, duration_secs: i64) {
    // Stack on top of remaining time if subscription is still active
    let base = sub_expiry(user_id).filter(|&e| e > now()).unwrap_or_else(now);
    let expiry = base + duration_secs;
    let _ = db().lock().unwrap().execute(
        "INSERT INTO subscriptions (user_id, expiry) VALUES (?1, ?2)
         ON CONFLICT(user_id) DO UPDATE SET expiry = excluded.expiry",
        params![user_id as i64, expiry],
    );
}

pub fn sub_days_left(user_id: u64) -> i64 {
    match sub_expiry(user_id) {
        Some(expiry) if expiry > now() => (expiry - now()) / 86400,
        _ => 0,
    }
}

pub fn sub_active(user_id: u64) -> bool {
    sub_days_left(user_id) > 0
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

/// Translate a UI string for the given user.
pub fn tr(user_id: u64, key: &str) -> &'static str {
    let lang = user_lang(user_id);
    t(&lang, key)
}

fn t(lang: &str, key: &str) -> &'static str {
    match key {
        "greeting" => match lang {
            "uk" => "Привіт! Я GemAibot.\nНадішліть будь-який текст — я поверну його.\nВикористайте /help для команд або /menu для кнопок.",
            "de" => "Hallo! Ich bin GemAibot.\nSende mir einen beliebigen Text und ich gebe ihn zurück.\n/help zeigt Befehle, /menu öffnet das Menü.",
            "pl" => "Cześć! Jestem GemAibot.\nWyślij dowolny tekst, a odeślę go z powrotem.\n/help pokaże komendy, /menu otworzy menu.",
            "es" => "¡Hola! Soy GemAibot.\nEnvíame cualquier texto y te lo devolveré.\n/help muestra los comandos, /menu abre el menú.",
            "fr" => "Bonjour ! Je suis GemAibot.\nEnvoie-moi n'importe quel texte et je te le renverrai.\n/help affiche les commandes, /menu ouvre le menu.",
            "ru" => "Привет! Я GemAibot.\nОтправь любой текст — я верну его обратно.\n/help покажет команды, /menu откроет меню.",
            "tr" => "Merhaba! Ben GemAibot'um.\nBana herhangi bir metin gönder, sana geri döneyim.\nKomutlar için /help, menü için /menu.",
            _ => "Hello! I'm GemAibot.\nSend me any text and I'll echo it back.\nUse /help for commands or /menu for buttons.",
        },
        "menu_title" => match lang {
            "uk" => "Оберіть дію:",
            "de" => "Wähle eine Aktion:",
            "pl" => "Wybierz akcję:",
            "es" => "Elige una acción:",
            "fr" => "Choisis une action :",
            "ru" => "Выбери действие:",
            "tr" => "Bir eylem seç:",
            _ => "Choose an action:",
        },
        "unknown_command" => match lang {
            "uk" => "Невідома команда. Використайте /help, щоб побачити команди.",
            "de" => "Unbekannter Befehl. /help zeigt alle Befehle.",
            "pl" => "Nieznana komenda. Użyj /help, aby zobaczyć komendy.",
            "es" => "Comando desconocido. Usa /help para ver los comandos.",
            "fr" => "Commande inconnue. Utilise /help pour voir les commandes.",
            "ru" => "Неизвестная команда. Используй /help, чтобы увидеть команды.",
            "tr" => "Bilinmeyen komut. Komutlar için /help kullan.",
            _ => "Unknown command. Use /help to see available commands.",
        },
        "echo_fmt" => match lang {
            "uk" => "Відлуння: {}",
            "de" => "Echo: {}",
            "pl" => "Echo: {}",
            "es" => "Eco: {}",
            "fr" => "Écho : {}",
            "ru" => "Эхо: {}",
            "tr" => "Yankı: {}",
            _ => "Echo: {}",
        },
        "you_said_fmt" => match lang {
            "uk" => "Ви написали: {}",
            "de" => "Du hast geschrieben: {}",
            "pl" => "Napisałeś: {}",
            "es" => "Dijiste: {}",
            "fr" => "Tu as dit : {}",
            "ru" => "Ты написал: {}",
            "tr" => "Şunu yazdın: {}",
            _ => "You said: {}",
        },
        "subscribe_offer" => match lang {
            "uk" => "ШІ-асистент потребує підписки.\nПідпишіться за {} Stars / {} дн. — безлімітні запити до ШІ.",
            "de" => "Der KI-Assistent erfordert ein Abo.\nAbonniere für {} Stars / {} Tage — unbegrenzte KI-Fragen.",
            "pl" => "Asystent AI wymaga subskrypcji.\nSubskrybuj za {} Stars / {} dni — nielimitowane pytania do AI.",
            "es" => "El asistente de IA requiere suscripción.\nSuscríbete por {} Stars / {} días — preguntas ilimitadas a la IA.",
            "fr" => "L'assistant IA nécessite un abonnement.\nAbonne-toi pour {} Stars / {} jours — questions IA illimitées.",
            "ru" => "AI-ассистент требует подписки.\nПодпишись за {} Stars / {} дней — безлимитные вопросы к AI.",
            "tr" => "AI asistanı abonelik gerektirir.\n{} Stars / {} gün için abone ol — sınırsız AI sorusu.",
            _ => "The AI assistant requires a subscription.\nSubscribe for {} Stars / {} days — unlimited AI questions.",
        },
        "price_label" => match lang {
            "uk" => "Підписка на ШІ",
            "de" => "KI-Abo",
            "pl" => "Subskrypcja AI",
            "es" => "Suscripción IA",
            "fr" => "Abonnement IA",
            "ru" => "Подписка AI",
            "tr" => "AI aboneliği",
            _ => "AI subscription",
        },
        "invoice_title" => match lang {
            "uk" => "Підписка на ШІ",
            "de" => "KI-Abo",
            "pl" => "Subskrypcja AI",
            "es" => "Suscripción IA",
            "fr" => "Abonnement IA",
            "ru" => "Подписка AI",
            "tr" => "AI aboneliği",
            _ => "AI subscription",
        },
        "invoice_desc" => match lang {
            "uk" => "Безлімітні запити /ai протягом 30 днів",
            "de" => "Unbegrenzte /ai-Anfragen für 30 Tage",
            "pl" => "Nielimitowane zapytania /ai przez 30 dni",
            "es" => "Preguntas /ai ilimitadas durante 30 días",
            "fr" => "Questions /ai illimitées pendant 30 jours",
            "ru" => "Безлимитные запросы /ai на 30 дней",
            "tr" => "30 gün boyunca sınırsız /ai sorusu",
            _ => "Unlimited /ai questions for 30 days",
        },
        "subscribed" => match lang {
            "uk" => "Оплату отримано! Підписка на ШІ активна протягом 30 днів.",
            "de" => "Zahlung erhalten! Dein KI-Abo ist jetzt 30 Tage aktiv.",
            "pl" => "Płatność otrzymana! Subskrypcja AI jest aktywna przez 30 dni.",
            "es" => "¡Pago recibido! Tu suscripción a la IA está activa por 30 días.",
            "fr" => "Paiement reçu ! Ton abonnement IA est actif pour 30 jours.",
            "ru" => "Оплата получена! Подписка AI активна на 30 дней.",
            "tr" => "Ödeme alındı! AI aboneliğin 30 gün boyunca aktif.",
            _ => "Payment received! Your AI subscription is now active for 30 days.",
        },
        "sub_active_fmt" => match lang {
            "uk" => "Ваша підписка на ШІ вже активна (залишилось {} дн.).",
            "de" => "Dein KI-Abo ist bereits aktiv (noch {} Tage).",
            "pl" => "Twoja subskrypcja AI jest już aktywna (pozostało {} dni).",
            "es" => "Tu suscripción a la IA ya está activa (quedan {} días).",
            "fr" => "Ton abonnement IA est déjà actif ({} jours restants).",
            "ru" => "Твоя подписка AI уже активна (осталось {} дн.).",
            "tr" => "AI aboneliğin zaten aktif ({} gün kaldı).",
            _ => "Your AI subscription is already active ({} days left).",
        },
        "ai_usage" => match lang {
            "uk" => "Використання: /ai <ваше питання>",
            "de" => "Verwendung: /ai <deine Frage>",
            "pl" => "Użycie: /ai <twoje pytanie>",
            "es" => "Uso: /ai <tu pregunta>",
            "fr" => "Usage : /ai <ta question>",
            "ru" => "Использование: /ai <твой вопрос>",
            "tr" => "Kullanım: /ai <sorun>",
            _ => "Usage: /ai <your question>",
        },
        "ai_need_sub" => match lang {
            "uk" => "ШІ-асистент потребує підписки. Використайте /subscribe, щоб оформити.",
            "de" => "Der KI-Assistent erfordert ein Abo. Nutze /subscribe.",
            "pl" => "Asystent AI wymaga subskrypcji. Użyj /subscribe.",
            "es" => "El asistente de IA requiere suscripción. Usa /subscribe.",
            "fr" => "L'assistant IA nécessite un abonnement. Utilise /subscribe.",
            "ru" => "AI-ассистент требует подписки. Используй /subscribe.",
            "tr" => "AI asistanı abonelik gerektirir. /subscribe kullan.",
            _ => "The AI assistant requires a subscription. Use /subscribe to get one.",
        },
        "ai_not_configured" => match lang {
            "uk" => "ШІ ще не налаштовано (відсутній API ключ).",
            "de" => "KI ist noch nicht konfiguriert (API-Schlüssel fehlt).",
            "pl" => "AI nie jest jeszcze skonfigurowane (brak klucza API).",
            "es" => "La IA aún no está configurada (falta la clave API).",
            "fr" => "L'IA n'est pas encore configurée (clé API manquante).",
            "ru" => "AI ещё не настроен (отсутствует API-ключ).",
            "tr" => "AI henüz yapılandırılmadı (API anahtarı eksik).",
            _ => "AI is not configured yet (missing API key).",
        },
        "ai_error" => match lang {
            "uk" => "Помилка ШІ: {}",
            "de" => "KI-Fehler: {}",
            "pl" => "Błąd AI: {}",
            "es" => "Error de IA: {}",
            "fr" => "Erreur IA : {}",
            "ru" => "Ошибка AI: {}",
            "tr" => "AI hatası: {}",
            _ => "AI error: {}",
        },
        "lang_prompt" => match lang {
            "uk" => "Доступні мови:\n{}",
            "de" => "Verfügbare Sprachen:\n{}",
            "pl" => "Dostępne języki:\n{}",
            "es" => "Idiomas disponibles:\n{}",
            "fr" => "Langues disponibles :\n{}",
            "ru" => "Доступные языки:\n{}",
            "tr" => "Mevcut diller:\n{}",
            _ => "Available languages:\n{}",
        },
        "lang_set_fmt" => match lang {
            "uk" => "Мову встановлено: {}.",
            "de" => "Sprache auf {} gesetzt.",
            "pl" => "Ustawiono język: {}.",
            "es" => "Idioma establecido: {}.",
            "fr" => "Langue définie : {}.",
            "ru" => "Язык установлен: {}.",
            "tr" => "Dil ayarlandı: {}.",
            _ => "Language set to {}.",
        },
        "lang_unknown" => match lang {
            "uk" => "Невідомий код мови. Використайте /lang <code>.\nДоступні: {}",
            "de" => "Unbekannter Sprachcode. Nutze /lang <code>.\nVerfügbar: {}",
            "pl" => "Nieznany kod języka. Użyj /lang <kod>.\nDostępne: {}",
            "es" => "Código de idioma desconocido. Usa /lang <code>.\nDisponibles: {}",
            "fr" => "Code de langue inconnu. Utilise /lang <code>.\nDisponibles : {}",
            "ru" => "Неизвестный код языка. Используй /lang <code>.\nДоступные: {}",
            "tr" => "Bilinmeyen dil kodu. /lang <kod> kullan.\nMevcut: {}",
            _ => "Unknown language code. Use /lang <code>.\nAvailable: {}",
        },
        "usage_calc" => match lang {
            "uk" => "Використання: /calc 2+2*3",
            "de" => "Verwendung: /calc 2+2*3",
            "pl" => "Użycie: /calc 2+2*3",
            "es" => "Uso: /calc 2+2*3",
            "fr" => "Usage : /calc 2+2*3",
            "ru" => "Использование: /calc 2+2*3",
            "tr" => "Kullanım: /calc 2+2*3",
            _ => "Usage: /calc 2+2*3",
        },
        "cannot_evaluate" => match lang {
            "uk" => "Не вдалося обчислити: {}",
            "de" => "Kann nicht ausgewertet werden: {}",
            "pl" => "Nie można obliczyć: {}",
            "es" => "No se puede evaluar: {}",
            "fr" => "Impossible d'évaluer : {}",
            "ru" => "Не удалось вычислить: {}",
            "tr" => "Değerlendirilemedi: {}",
            _ => "Cannot evaluate: {}",
        },
        "usage_translate" => match lang {
            "uk" => "Використання: /translate <мова> <текст>\nПриклад: /translate en привіт світ",
            "de" => "Verwendung: /translate <sprache> <text>\nBeispiel: /translate en hallo welt",
            "pl" => "Użycie: /translate <język> <tekst>\nPrzykład: /translate en cześć świat",
            "es" => "Uso: /translate <idioma> <texto>\nEjemplo: /translate en hola mundo",
            "fr" => "Usage : /translate <langue> <texte>\nExemple : /translate en bonjour monde",
            "ru" => "Использование: /translate <язык> <текст>\nПример: /translate en привет мир",
            "tr" => "Kullanım: /translate <dil> <metin>\nÖrnek: /translate en merhaba dünya",
            _ => "Usage: /translate <target_lang> <text>\nExample: /translate uk hello world",
        },
        "nothing_translate" => match lang {
            "uk" => "Немає що перекладати.",
            "de" => "Nichts zu übersetzen.",
            "pl" => "Nie ma czego tłumaczyć.",
            "es" => "Nada que traducir.",
            "fr" => "Rien à traduire.",
            "ru" => "Нечего переводить.",
            "tr" => "Çevrilecek bir şey yok.",
            _ => "Nothing to translate.",
        },
        "not_admin" => match lang {
            "uk" => "Ви не маєте прав для цієї команди.",
            "de" => "Du bist nicht berechtigt, diesen Befehl zu nutzen.",
            "pl" => "Nie masz uprawnień do tej komendy.",
            "es" => "No estás autorizado para usar este comando.",
            "fr" => "Tu n'es pas autorisé à utiliser cette commande.",
            "ru" => "У тебя нет прав на эту команду.",
            "tr" => "Bu komutu kullanma yetkin yok.",
            _ => "You are not authorized to use this command.",
        },
        "myid_fmt" => match lang {
            "uk" => "Ваш Telegram ID: {}",
            "de" => "Deine Telegram-ID: {}",
            "pl" => "Twoje Telegram ID: {}",
            "es" => "Tu ID de Telegram: {}",
            "fr" => "Ton ID Telegram : {}",
            "ru" => "Твой Telegram ID: {}",
            "tr" => "Telegram ID'n: {}",
            _ => "Your Telegram ID: {}",
        },
        "grant_done_fmt" => match lang {
            "uk" => "Надано {} дн. підписки ШІ користувачу {}.",
            "de" => "{} Tage KI-Abo an Nutzer {} vergeben.",
            "pl" => "Przyznano {} dni subskrypcji AI użytkownikowi {}.",
            "es" => "Suscripción de IA de {} días concedida al usuario {}.",
            "fr" => "Abonnement IA de {} jours accordé à l'utilisateur {}.",
            "ru" => "Выдана подписка AI на {} дн. пользователю {}.",
            "tr" => "Kullanıcı {} için {} günlük AI aboneliği verildi.",
            _ => "Granted {} days of AI subscription to user {}.",
        },
        "grant_usage" => match lang {
            "uk" => "Використання: відповіддю на повідомлення /grant [дні], або /grant <id> [дні]",
            "de" => "Verwendung: antworte auf eine Nachricht mit /grant [Tage] oder /grant <id> [Tage]",
            "pl" => "Użycie: odpowiedz na wiadomość /grant [dni] lub /grant <id> [dni]",
            "es" => "Uso: responde a un mensaje con /grant [días] o /grant <id> [días]",
            "fr" => "Usage : réponds à un message avec /grant [jours] ou /grant <id> [jours]",
            "ru" => "Использование: ответь на сообщение /grant [дни] или /grant <id> [дни]",
            "tr" => "Kullanım: bir mesaja /grant [gün] ile yanıt ver veya /grant <id> [gün]",
            _ => "Usage: reply to a user's message with /grant [days], or /grant <user_id> [days]",
        },
        "grant_notify_fmt" => match lang {
            "uk" => "Вам надано {} дн. підписки на ШІ! Користуйтеся /ai.",
            "de" => "Du hast {} Tage KI-Abo erhalten! Nutze /ai.",
            "pl" => "Otrzymałeś {} dni subskrypcji AI! Użyj /ai.",
            "es" => "¡Recibiste {} días de suscripción IA! Usa /ai.",
            "fr" => "Tu as reçu {} jours d'abonnement IA ! Utilise /ai.",
            "ru" => "Тебе выдана подписка AI на {} дн.! Используй /ai.",
            "tr" => "{} günlük AI aboneliği aldın! /ai kullan.",
            _ => "You received {} days of AI subscription! Use /ai.",
        },
        "generic_error" => match lang {
            "uk" => "Вибачте, щось пішло не так: {}",
            "de" => "Entschuldigung, etwas ist schiefgelaufen: {}",
            "pl" => "Przepraszam, coś poszło nie tak: {}",
            "es" => "Lo siento, algo salió mal: {}",
            "fr" => "Désolé, une erreur s'est produite : {}",
            "ru" => "Извините, что-то пошло не так: {}",
            "tr" => "Üzgünüm, bir şeyler ters gitti: {}",
            _ => "Sorry, something went wrong: {}",
        },
        "poll_usage" => match lang {
            "uk" => "Використання: /poll Питання? | варіант1 | варіант2 | ...",
            "de" => "Verwendung: /poll Frage? | Option1 | Option2 | ...",
            "pl" => "Użycie: /poll Pytanie? | opcja1 | opcja2 | ...",
            "es" => "Uso: /poll Pregunta? | opción1 | opción2 | ...",
            "fr" => "Usage : /poll Question? | option1 | option2 | ...",
            "ru" => "Использование: /poll Вопрос? | вариант1 | вариант2 | ...",
            "tr" => "Kullanım: /poll Soru? | seçenek1 | seçenek2 | ...",
            _ => "Usage: /poll Question? | option1 | option2 | ...",
        },
        "kb_shown" => match lang {
            "uk" => "Клавіатуру команд увімкнено.",
            "de" => "Befehls-Tastatur aktiviert.",
            "pl" => "Klawiatura komend włączona.",
            "es" => "Teclado de comandos activado.",
            "fr" => "Clavier de commandes activé.",
            "ru" => "Клавиатура команд включена.",
            "tr" => "Komut klavyesi açıldı.",
            _ => "Command keyboard enabled.",
        },
        "kb_hidden" => match lang {
            "uk" => "Клавіатуру приховано.",
            "de" => "Tastatur ausgeblendet.",
            "pl" => "Klawiatura ukryta.",
            "es" => "Teclado oculto.",
            "fr" => "Clavier masqué.",
            "ru" => "Клавиатура скрыта.",
            "tr" => "Klavye gizlendi.",
            _ => "Keyboard hidden.",
        },
        "keyboard_hint" => match lang {
            "uk" => "Оберіть команду...",
            "de" => "Befehl wählen...",
            "pl" => "Wybierz komendę...",
            "es" => "Elige un comando...",
            "fr" => "Choisis une commande...",
            "ru" => "Выберите команду...",
            "tr" => "Komut seçin...",
            _ => "Choose a command...",
        },
        "inline_error" => match lang {
            "uk" => "Помилка: {}",
            "de" => "Fehler: {}",
            "pl" => "Błąd: {}",
            "es" => "Error: {}",
            "fr" => "Erreur : {}",
            "ru" => "Ошибка: {}",
            "tr" => "Hata: {}",
            _ => "Error: {}",
        },
        "inline_usage" => match lang {
            "uk" => "GemAibot — команди: joke, quote, fact, weather <місто>, calc <вираз>, translate <мова> <текст>. Повний список: {url}",
            "de" => "GemAibot — Befehle: joke, quote, fact, weather <stadt>, calc <ausdruck>, translate <sprache> <text>. Alle Features: {url}",
            "pl" => "GemAibot — komendy: joke, quote, fact, weather <miasto>, calc <wyrażenie>, translate <język> <tekst>. Wszystko: {url}",
            "es" => "GemAibot — comandos: joke, quote, fact, weather <ciudad>, calc <expresión>, translate <idioma> <texto>. Todo: {url}",
            "fr" => "GemAibot — commandes : joke, quote, fact, weather <ville>, calc <expression>, translate <langue> <texte>. Tout : {url}",
            "ru" => "GemAibot — команды: joke, quote, fact, weather <город>, calc <выражение>, translate <язык> <текст>. Всё: {url}",
            "tr" => "GemAibot — komutlar: joke, quote, fact, weather <şehir>, calc <ifade>, translate <dil> <metin>. Tümü: {url}",
            _ => "GemAibot — commands: joke, quote, fact, weather <city>, calc <expr>, translate <lang> <text>. Everything: {url}",
        },
        "help_text" => match lang {
            "uk" => "Команди GemAibot:\n/start — привітання\n/help — ця довідка\n/menu — меню з кнопками\n/lang <код> — мова (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — підписка на ШІ\n/ai <питання> — запит до ШІ (Gemini)\n/joke — жарт\n/quote — цитата\n/fact — факт\n/weather <місто> — погода\n/calc <вираз> — калькулятор\n/translate <мова> <текст> — переклад\n/poll <питання> | <вар1> | <вар2> — опитування\n/echo <текст> — повернути текст\n/myid — ваш Telegram ID\n/keyboard — клавіатура команд\n/hide — сховати клавіатуру",
            "de" => "GemAibot-Befehle:\n/start — Begrüßung\n/help — diese Hilfe\n/menu — Button-Menü\n/lang <code> — Sprache (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — KI-Abo\n/ai <frage> — KI-Frage (Gemini)\n/joke — Witz\n/quote — Zitat\n/fact — Fakt\n/weather <stadt> — Wetter\n/calc <ausdruck> — Rechner\n/translate <sprache> <text> — Übersetzung\n/poll <frage> | <opt1> | <opt2> — Umfrage\n/echo <text> — Text zurückgeben\n/myid — deine Telegram-ID\n/keyboard — Befehls-Tastatur\n/hide — Tastatur ausblenden",
            "pl" => "Komendy GemAibot:\n/start — powitanie\n/help — ta pomoc\n/menu — menu z przyciskami\n/lang <kod> — język (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — subskrypcja AI\n/ai <pytanie> — pytanie do AI (Gemini)\n/joke — żart\n/quote — cytat\n/fact — fakt\n/weather <miasto> — pogoda\n/calc <wyrażenie> — kalkulator\n/translate <język> <tekst> — tłumaczenie\n/poll <pytanie> | <op1> | <op2> — ankieta\n/echo <tekst> — zwróć tekst\n/myid — twoje Telegram ID\n/keyboard — klawiatura komend\n/hide — ukryj klawiaturę",
            "es" => "Comandos de GemAibot:\n/start — saludo\n/help — esta ayuda\n/menu — menú con botones\n/lang <código> — idioma (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — suscripción IA\n/ai <pregunta> — pregunta a la IA (Gemini)\n/joke — chiste\n/quote — cita\n/fact — dato\n/weather <ciudad> — clima\n/calc <expresión> — calculadora\n/translate <idioma> <texto> — traducción\n/poll <pregunta> | <op1> | <op2> — encuesta\n/echo <texto> — devolver texto\n/myid — tu ID de Telegram\n/keyboard — teclado de comandos\n/hide — ocultar teclado",
            "fr" => "Commandes GemAibot :\n/start — accueil\n/help — cette aide\n/menu — menu à boutons\n/lang <code> — langue (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — abonnement IA\n/ai <question> — question à l'IA (Gemini)\n/joke — blague\n/quote — citation\n/fact — fait\n/weather <ville> — météo\n/calc <expression> — calculatrice\n/translate <langue> <texte> — traduction\n/poll <question> | <o1> | <o2> — sondage\n/echo <texte> — renvoyer le texte\n/myid — ton ID Telegram\n/keyboard — clavier de commandes\n/hide — masquer le clavier",
            "ru" => "Команды GemAibot:\n/start — приветствие\n/help — эта справка\n/menu — меню с кнопками\n/lang <код> — язык (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — подписка на ИИ\n/ai <вопрос> — вопрос к ИИ (Gemini)\n/joke — шутка\n/quote — цитата\n/fact — факт\n/weather <город> — погода\n/calc <выражение> — калькулятор\n/translate <язык> <текст> — перевод\n/poll <вопрос> | <в1> | <в2> — опрос\n/echo <текст> — вернуть текст\n/myid — твой Telegram ID\n/keyboard — клавиатура команд\n/hide — скрыть клавиатуру",
            "tr" => "GemAibot komutları:\n/start — karşılama\n/help — bu yardım\n/menu — butonlu menü\n/lang <kod> — dil (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — AI aboneliği\n/ai <soru> — AI'a soru (Gemini)\n/joke — şaka\n/quote — alıntı\n/fact — bilgi\n/weather <şehir> — hava durumu\n/calc <ifade> — hesap makinesi\n/translate <dil> <metin> — çeviri\n/poll <soru> | <s1> | <s2> — anket\n/echo <metin> — metni geri ver\n/myid — Telegram ID'n\n/keyboard — komut klavyesi\n/hide — klavyeyi gizle",
            _ => "GemAibot commands:\n/start — greeting\n/help — this help\n/menu — button menu\n/lang <code> — language (en, uk, de, pl, es, fr, ru, tr)\n/subscribe — AI subscription\n/ai <question> — ask AI (Gemini)\n/joke — joke\n/quote — quote\n/fact — fact\n/weather <city> — weather\n/calc <expr> — calculator\n/translate <lang> <text> — translation\n/poll <question> | <opt1> | <opt2> — poll\n/echo <text> — echo text\n/myid — your Telegram ID\n/keyboard — command keyboard\n/hide — hide keyboard",
        },
        "btn_joke" => match lang {
            "uk" => "Жарт", "de" => "Witz", "pl" => "Żart", "es" => "Chiste",
            "fr" => "Blague", "ru" => "Шутка", "tr" => "Şaka", _ => "Joke",
        },
        "btn_quote" => match lang {
            "uk" => "Цитата", "de" => "Zitat", "pl" => "Cytat", "es" => "Cita",
            "fr" => "Citation", "ru" => "Цитата", "tr" => "Alıntı", _ => "Quote",
        },
        "btn_fact" => match lang {
            "uk" => "Факт", "de" => "Fakt", "pl" => "Fakt", "es" => "Dato",
            "fr" => "Fait", "ru" => "Факт", "tr" => "Bilgi", _ => "Fact",
        },
        "btn_menu" => match lang {
            "uk" => "Меню", "de" => "Menü", "pl" => "Menu", "es" => "Menú",
            "fr" => "Menu", "ru" => "Меню", "tr" => "Menü", _ => "Menu",
        },
        "btn_help" => match lang {
            "uk" => "Допомога", "de" => "Hilfe", "pl" => "Pomoc", "es" => "Ayuda",
            "fr" => "Aide", "ru" => "Помощь", "tr" => "Yardım", _ => "Help",
        },
        "btn_subscribe" => match lang {
            "uk" => "Підписка", "de" => "Abo", "pl" => "Subskrypcja", "es" => "Suscripción",
            "fr" => "Abonnement", "ru" => "Подписка", "tr" => "Abonelik", _ => "Subscribe",
        },
        "btn_share_bot" => match lang {
            "uk" => "Поділитися GemAibot", "de" => "GemAibot teilen", "pl" => "Udostępnij GemAibot",
            "es" => "Compartir GemAibot", "fr" => "Partager GemAibot", "ru" => "Поделиться GemAibot",
            "tr" => "GemAibot'u paylaş", _ => "Share GemAibot",
        },
        "btn_share_joke" => match lang {
            "uk" => "Поділитися жартом", "de" => "Witz teilen", "pl" => "Udostępnij żart",
            "es" => "Compartir chiste", "fr" => "Partager une blague", "ru" => "Поделиться шуткой",
            "tr" => "Şaka paylaş", _ => "Share a joke",
        },
        "btn_weather" => match lang {
            "uk" => "Погода", "de" => "Wetter", "pl" => "Pogoda", "es" => "Clima",
            "fr" => "Météo", "ru" => "Погода", "tr" => "Hava", _ => "Weather",
        },
        "btn_calc" => match lang {
            "uk" => "Калькулятор", "de" => "Rechner", "pl" => "Kalkulator", "es" => "Calculadora",
            "fr" => "Calculatrice", "ru" => "Калькулятор", "tr" => "Hesap", _ => "Calc",
        },
        "btn_translate" => match lang {
            "uk" => "Переклад", "de" => "Übersetzen", "pl" => "Tłumacz", "es" => "Traducir",
            "fr" => "Traduire", "ru" => "Перевод", "tr" => "Çeviri", _ => "Translate",
        },
        "btn_ai" => match lang {
            "uk" => "ШІ", "de" => "KI", "pl" => "AI", "es" => "IA",
            "fr" => "IA", "ru" => "ИИ", "tr" => "AI", _ => "AI",
        },
        "btn_hide" => match lang {
            "uk" => "Сховати", "de" => "Ausblenden", "pl" => "Ukryj", "es" => "Ocultar",
            "fr" => "Masquer", "ru" => "Скрыть", "tr" => "Gizle", _ => "Hide",
        },
        "usage_weather" => match lang {
            "uk" => "Використання: /weather <місто>\nПриклад: /weather Kyiv",
            "de" => "Verwendung: /weather <stadt>\nBeispiel: /weather Berlin",
            "pl" => "Użycie: /weather <miasto>\nPrzykład: /weather Warszawa",
            "es" => "Uso: /weather <ciudad>\nEjemplo: /weather Madrid",
            "fr" => "Usage : /weather <ville>\nExemple : /weather Paris",
            "ru" => "Использование: /weather <город>\nПример: /weather Москва",
            "tr" => "Kullanım: /weather <şehir>\nÖrnek: /weather İstanbul",
            _ => "Usage: /weather <city>\nExample: /weather London",
        },
        _ => "",
    }
}
