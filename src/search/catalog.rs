use crate::config::Language;
use crate::search::fuzzy::normalize;

#[derive(Debug, Clone)]
pub struct GlyphItem {
    pub glyph: &'static str,
    pub category: &'static str,
    pub uk: &'static str,
    pub en: &'static str,
    pub aliases: &'static str,
    pub flag_iso: Option<&'static str>,
}

impl GlyphItem {
    pub fn name(&self, lang: Language) -> &'static str {
        match lang {
            Language::Uk => self.uk,
            Language::En => self.en,
        }
    }

    pub fn is_kaomoji(&self) -> bool {
        self.category == "kaomoji"
    }

    pub fn unicode_label(&self, lang: Language) -> String {
        if self.is_kaomoji() {
            return match lang {
                Language::Uk => "Каомодзі".to_string(),
                Language::En => "Kaomoji".to_string(),
            };
        }
        self.glyph
            .chars()
            .filter(|&c| c != '\u{fe0f}')
            .map(|c| format!("U+{:04X}", c as u32))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn matches(&self, normalized_query: &str, group_uk: &str, group_en: &str) -> bool {
        if normalized_query.is_empty() {
            return true;
        }
        let haystack = normalize(&format!(
            "{} {} {} {} {} {}",
            self.glyph, self.uk, self.en, self.aliases, group_uk, group_en
        ));
        normalized_query
            .split_whitespace()
            .all(|term| haystack.contains(term))
    }
}

#[derive(Debug, Clone)]
pub struct GlyphGroup {
    pub icon: &'static str,
    pub uk: &'static str,
    pub en: &'static str,
    pub items: &'static [GlyphItem],
}

impl GlyphGroup {
    pub fn title(&self, lang: Language) -> &'static str {
        match lang {
            Language::Uk => self.uk,
            Language::En => self.en,
        }
    }
}

macro_rules! g {
    ($glyph:expr, $cat:expr, $uk:expr, $en:expr, $aliases:expr) => {
        GlyphItem {
            glyph: $glyph,
            category: $cat,
            uk: $uk,
            en: $en,
            aliases: $aliases,
            flag_iso: None,
        }
    };
    ($glyph:expr, $cat:expr, $uk:expr, $en:expr, $aliases:expr, $iso:expr) => {
        GlyphItem {
            glyph: $glyph,
            category: $cat,
            uk: $uk,
            en: $en,
            aliases: $aliases,
            flag_iso: Some($iso),
        }
    };
}

static EMOJI_SMILE: &[GlyphItem] = &[
    g!("😀", "smile", "Усмішка", "Grinning face", "усміхнений smile щастя"),
    g!("😃", "smile", "Радість", "Happy face", "joy"),
    g!("😄", "smile", "Широка усмішка", "Big smile", "радість"),
    g!("😁", "smile", "Сяюча усмішка", "Beaming face", "grin"),
    g!("😆", "smile", "Регіт", "Laughing", "сміх"),
    g!("😅", "smile", "Усмішка з краплею поту", "Grinning face with sweat", ""),
    g!("🤣", "smile", "Качаюся від сміху", "Rolling on the floor laughing", "rofl лол"),
    g!("😂", "smile", "Сльози радості", "Tears of joy", "haha lol сміх"),
    g!("🙂", "smile", "Легка усмішка", "Slightly smiling face", "посмішка"),
    g!("🙃", "smile", "Догори дриґом", "Upside-down face", ""),
    g!("😉", "smile", "Підморгування", "Wink", "підморгнути"),
    g!("😊", "smile", "Зніяковіла усмішка", "Smiling eyes", "blush"),
    g!("😇", "smile", "Янгол", "Angel", "halo"),
    g!("🥰", "smile", "Закохане обличчя", "Smiling face with hearts", "любов love"),
    g!("😍", "smile", "Закохані очі", "Heart eyes", "кохання"),
    g!("🤩", "smile", "У захваті", "Star-struck", ""),
    g!("😘", "smile", "Повітряний поцілунок", "Blowing a kiss", ""),
    g!("😗", "smile", "Поцілунок", "Kiss", ""),
    g!("☺️", "smile", "Щасливе обличчя", "Smiling face", ""),
    g!("😚", "smile", "Поцілунок із заплющеними очима", "Kiss with closed eyes", ""),
    g!("😋", "smile", "Смакота", "Yummy", ""),
    g!("😛", "smile", "Показує язика", "Face with tongue", ""),
    g!("😜", "smile", "Пустотливе обличчя", "Winking face with tongue", ""),
    g!("🤪", "smile", "Кумедне обличчя", "Zany face", ""),
    g!("🤗", "smile", "Обійми", "Hug", ""),
    g!("🤭", "smile", "Прикритий рот", "Hand over mouth", ""),
    g!("🤫", "smile", "Тиша", "Shushing face", ""),
    g!("🤔", "smile", "Роздуми", "Thinking", "думка думаю хм"),
    g!("🤐", "smile", "Рот на замку", "Zipper-mouth face", ""),
    g!("🤨", "smile", "Скепсис", "Raised eyebrow", ""),
    g!("😐", "smile", "Байдуже обличчя", "Neutral face", ""),
    g!("😶", "smile", "Без слів", "Speechless", ""),
    g!("🙄", "smile", "Закочені очі", "Rolling eyes", ""),
    g!("😏", "smile", "Хитра усмішка", "Smirk", ""),
    g!("😴", "smile", "Сон", "Sleeping", "спати"),
    g!("😷", "smile", "Медична маска", "Medical mask", ""),
    g!("🥳", "smile", "Свято", "Party face", ""),
    g!("😎", "smile", "У сонцезахисних окулярах", "Sunglasses", "cool круто"),
    g!("🤓", "smile", "В окулярах", "Nerd", ""),
    g!("🧐", "smile", "Монокль", "Monocle", ""),
    g!("😮", "smile", "Здивування", "Surprise", ""),
    g!("😳", "smile", "Зніяковіння", "Flushed", ""),
    g!("🥺", "smile", "Благаю", "Pleading face", ""),
    g!("😢", "smile", "Сльоза", "Crying", "плач сум"),
    g!("😭", "smile", "Ридання", "Sobbing", "сльози"),
    g!("😱", "smile", "Крик", "Screaming", ""),
    g!("😡", "smile", "Злість", "Angry", ""),
    g!("🤯", "smile", "Вибух мозку", "Mind blown", ""),
];

static EMOJI_HAND: &[GlyphItem] = &[
    g!("👋", "hand", "Помах рукою", "Waving hand", "hi привіт"),
    g!("🤚", "hand", "Піднята долоня", "Raised back of hand", ""),
    g!("✋", "hand", "Піднята рука", "Raised hand", ""),
    g!("👌", "hand", "Усе гаразд", "OK hand", ""),
    g!("🤌", "hand", "Зведені пальці", "Pinched fingers", ""),
    g!("✌️", "hand", "Перемога", "Victory", "peace мир"),
    g!("🤞", "hand", "Схрещені пальці", "Fingers crossed", ""),
    g!("🤟", "hand", "Люблю тебе", "Love-you gesture", ""),
    g!("🤘", "hand", "Рок", "Sign of the horns", ""),
    g!("🤙", "hand", "Подзвони", "Call me", ""),
    g!("👈", "hand", "Указівний палець ліворуч", "Pointing left", ""),
    g!("👉", "hand", "Указівний палець праворуч", "Pointing right", ""),
    g!("👆", "hand", "Указівний палець угору", "Pointing up", ""),
    g!("👇", "hand", "Указівний палець униз", "Pointing down", ""),
    g!("👍", "hand", "Палець угору", "Thumbs up", "лайк like добре"),
    g!("👎", "hand", "Палець униз", "Thumbs down", "dislike"),
    g!("👏", "hand", "Оплески", "Clapping hands", ""),
    g!("🙌", "hand", "Підняті руки", "Raising hands", ""),
    g!("🤝", "hand", "Рукостискання", "Handshake", ""),
    g!("🙏", "hand", "Складені долоні", "Folded hands", "дякую please thanks молитва"),
    g!("💪", "hand", "Біцепс", "Flexed biceps", "сила strong"),
    g!("👀", "hand", "Очі", "Eyes", ""),
    g!("🧑‍💻", "hand", "Розробник", "Technologist", "програміст developer"),
    g!("🤷", "hand", "Знизування плечима", "Shrug", ""),
];

static EMOJI_LEAF: &[GlyphItem] = &[
    g!("🐶", "leaf", "Собака", "Dog", ""),
    g!("🐱", "leaf", "Кіт", "Cat", "кішка"),
    g!("🐭", "leaf", "Миша", "Mouse", ""),
    g!("🐰", "leaf", "Кролик", "Rabbit", ""),
    g!("🦊", "leaf", "Лисиця", "Fox", ""),
    g!("🐻", "leaf", "Ведмідь", "Bear", ""),
    g!("🐼", "leaf", "Панда", "Panda", ""),
    g!("🐨", "leaf", "Коала", "Koala", ""),
    g!("🐯", "leaf", "Тигр", "Tiger", ""),
    g!("🦁", "leaf", "Лев", "Lion", ""),
    g!("🐮", "leaf", "Корова", "Cow", ""),
    g!("🐷", "leaf", "Порося", "Pig", ""),
    g!("🐸", "leaf", "Жаба", "Frog", ""),
    g!("🐵", "leaf", "Мавпа", "Monkey", ""),
    g!("🐧", "leaf", "Пінгвін", "Penguin", ""),
    g!("🦉", "leaf", "Сова", "Owl", ""),
    g!("🦋", "leaf", "Метелик", "Butterfly", ""),
    g!("🐝", "leaf", "Бджола", "Bee", ""),
    g!("🐬", "leaf", "Дельфін", "Dolphin", ""),
    g!("🌿", "leaf", "Гілочка", "Herb", ""),
    g!("🌱", "leaf", "Паросток", "Seedling", ""),
    g!("🍀", "leaf", "Конюшина", "Clover", ""),
    g!("🌻", "leaf", "Соняшник", "Sunflower", ""),
    g!("🌷", "leaf", "Тюльпан", "Tulip", ""),
    g!("☀️", "leaf", "Сонце", "Sun", ""),
    g!("🌙", "leaf", "Місяць", "Moon", ""),
    g!("⭐", "leaf", "Зірка", "Star", ""),
    g!("🌈", "leaf", "Веселка", "Rainbow", ""),
    g!("⚡", "leaf", "Блискавка", "Lightning", "енергія zap spark"),
    g!("❄️", "leaf", "Сніжинка", "Snowflake", ""),
    g!("🔥", "leaf", "Вогонь", "Fire", "полум’я гаряче flame hot"),
    g!("🌊", "leaf", "Хвиля", "Wave", ""),
];

static EMOJI_APPLE: &[GlyphItem] = &[
    g!("🍏", "apple", "Зелене яблуко", "Green apple", ""),
    g!("🍎", "apple", "Яблуко", "Apple", ""),
    g!("🍐", "apple", "Груша", "Pear", ""),
    g!("🍊", "apple", "Апельсин", "Orange", ""),
    g!("🍋", "apple", "Лимон", "Lemon", ""),
    g!("🍌", "apple", "Банан", "Banana", ""),
    g!("🍉", "apple", "Кавун", "Watermelon", ""),
    g!("🍇", "apple", "Виноград", "Grapes", ""),
    g!("🍓", "apple", "Полуниця", "Strawberry", ""),
    g!("🍒", "apple", "Вишні", "Cherries", ""),
    g!("🥑", "apple", "Авокадо", "Avocado", ""),
    g!("🥐", "apple", "Круасан", "Croissant", ""),
    g!("🍔", "apple", "Бургер", "Burger", ""),
    g!("🍕", "apple", "Піца", "Pizza", ""),
    g!("🍣", "apple", "Суші", "Sushi", ""),
    g!("🍜", "apple", "Локшина", "Noodles", ""),
    g!("🍰", "apple", "Торт", "Cake", ""),
    g!("🍩", "apple", "Пончик", "Doughnut", ""),
    g!("🍫", "apple", "Шоколад", "Chocolate", ""),
    g!("☕", "apple", "Кава", "Coffee", "чашка"),
    g!("🍵", "apple", "Чай", "Tea", ""),
    g!("🍷", "apple", "Вино", "Wine", ""),
    g!("🍺", "apple", "Пиво", "Beer", ""),
    g!("🥂", "apple", "Келихи", "Cheers", ""),
];

static EMOJI_CAR: &[GlyphItem] = &[
    g!("🚗", "car", "Автомобіль", "Car", "машина"),
    g!("🚕", "car", "Таксі", "Taxi", ""),
    g!("🚌", "car", "Автобус", "Bus", ""),
    g!("🚲", "car", "Велосипед", "Bicycle", ""),
    g!("🚆", "car", "Потяг", "Train", ""),
    g!("✈️", "car", "Літак", "Airplane", ""),
    g!("🚀", "car", "Ракета", "Rocket", "старт запуск launch"),
    g!("⛵", "car", "Вітрильник", "Sailboat", ""),
    g!("🏠", "car", "Будинок", "House", "дім home"),
    g!("🏙️", "car", "Місто", "City", ""),
    g!("🏕️", "car", "Намет", "Camping", ""),
    g!("🏔️", "car", "Гори", "Mountains", ""),
    g!("🏝️", "car", "Острів", "Island", ""),
    g!("🌍", "car", "Земля", "Globe", "world світ"),
    g!("🧭", "car", "Компас", "Compass", ""),
    g!("🗺️", "car", "Карта", "Map", ""),
];

static EMOJI_BALL: &[GlyphItem] = &[
    g!("⚽", "ball", "Футбол", "Football", ""),
    g!("🏀", "ball", "Баскетбол", "Basketball", ""),
    g!("🎾", "ball", "Теніс", "Tennis", ""),
    g!("🏐", "ball", "Волейбол", "Volleyball", ""),
    g!("🏆", "ball", "Кубок", "Trophy", ""),
    g!("🥇", "ball", "Золота медаль", "Gold medal", ""),
    g!("🎯", "ball", "Мета", "Target", "ціль"),
    g!("🎮", "ball", "Відеоігри", "Games", ""),
    g!("🎨", "ball", "Палітра", "Palette", "мистецтво art"),
    g!("🎵", "ball", "Нота", "Music note", ""),
    g!("🎸", "ball", "Гітара", "Guitar", ""),
    g!("🎤", "ball", "Мікрофон", "Microphone", ""),
    g!("🎂", "ball", "День народження", "Birthday cake", ""),
    g!("🎁", "ball", "Подарунок", "Gift", ""),
    g!("🎈", "ball", "Повітряна кулька", "Balloon", ""),
    g!("🎉", "ball", "Хлопавка", "Party popper", "свято вітаю celebrate"),
];

static EMOJI_BULB: &[GlyphItem] = &[
    g!("💻", "bulb", "Ноутбук", "Laptop", "комп’ютер computer"),
    g!("🖥️", "bulb", "Монітор", "Monitor", ""),
    g!("⌨️", "bulb", "Клавіатура", "Keyboard", ""),
    g!("📱", "bulb", "Телефон", "Phone", ""),
    g!("📷", "bulb", "Фотоапарат", "Camera", ""),
    g!("🎧", "bulb", "Навушники", "Headphones", ""),
    g!("💡", "bulb", "Лампочка", "Light bulb", "ідея idea"),
    g!("🔋", "bulb", "Батарея", "Battery", ""),
    g!("🔑", "bulb", "Ключ", "Key", ""),
    g!("🔒", "bulb", "Замок", "Lock", ""),
    g!("🔔", "bulb", "Дзвінок", "Bell", ""),
    g!("⏰", "bulb", "Будильник", "Alarm clock", ""),
    g!("📎", "bulb", "Скріпка", "Paperclip", ""),
    g!("📌", "bulb", "Кнопка", "Pushpin", "pin закріпити"),
    g!("📝", "bulb", "Нотатка", "Memo", ""),
    g!("📚", "bulb", "Книги", "Books", ""),
    g!("📁", "bulb", "Папка", "Folder", ""),
    g!("📋", "bulb", "Буфер", "Clipboard", ""),
    g!("📦", "bulb", "Пакунок", "Package", ""),
    g!("📈", "bulb", "Графік", "Chart", ""),
    g!("🛠️", "bulb", "Інструменти", "Tools", ""),
    g!("🔍", "bulb", "Пошук", "Search", ""),
    g!("📍", "bulb", "Мітка", "Location", ""),
    g!("💬", "bulb", "Повідомлення", "Message", ""),
];

static EMOJI_HEART: &[GlyphItem] = &[
    g!("❤️", "heart", "Червоне серце", "Red heart", "кохання любов love"),
    g!("🧡", "heart", "Помаранчеве серце", "Orange heart", ""),
    g!("💛", "heart", "Жовте серце", "Yellow heart", ""),
    g!("💚", "heart", "Зелене серце", "Green heart", ""),
    g!("💙", "heart", "Синє серце", "Blue heart", ""),
    g!("💜", "heart", "Фіолетове серце", "Purple heart", ""),
    g!("🖤", "heart", "Чорне серце", "Black heart", ""),
    g!("🤍", "heart", "Біле серце", "White heart", ""),
    g!("💔", "heart", "Розбите серце", "Broken heart", ""),
    g!("💕", "heart", "Два серця", "Two hearts", ""),
    g!("✨", "heart", "Іскри", "Sparkles", "магія блиск magic"),
    g!("💯", "heart", "Сто балів", "Hundred points", ""),
    g!("✅", "heart", "Позначка", "Check mark", "галочка готово"),
    g!("❌", "heart", "Хрестик", "Cross mark", ""),
    g!("⚠️", "heart", "Увага", "Warning", ""),
    g!("❓", "heart", "Знак питання", "Question mark", ""),
];

static EMOJI_FLAGS: &[GlyphItem] = &[
    g!("🇺🇦", "flag", "Україна", "Ukraine", "ua укр", "ua"),
    g!("🇪🇺", "flag", "Європейський Союз", "European Union", "eu єс", "eu"),
    g!("🇵🇱", "flag", "Польща", "Poland", "pl", "pl"),
    g!("🇬🇧", "flag", "Велика Британія", "United Kingdom", "gb uk", "gb"),
    g!("🇺🇸", "flag", "США", "United States", "us usa", "us"),
    g!("🇨🇦", "flag", "Канада", "Canada", "ca", "ca"),
    g!("🇯🇵", "flag", "Японія", "Japan", "jp", "jp"),
    g!("🇩🇪", "flag", "Німеччина", "Germany", "de", "de"),
    g!("🇫🇷", "flag", "Франція", "France", "fr", "fr"),
    g!("🇮🇹", "flag", "Італія", "Italy", "it", "it"),
    g!("🇪🇸", "flag", "Іспанія", "Spain", "es", "es"),
    g!("🇵🇹", "flag", "Португалія", "Portugal", "pt", "pt"),
    g!("🇦🇺", "flag", "Австралія", "Australia", "au", "au"),
    g!("🇨🇿", "flag", "Чехія", "Czechia", "cz", "cz"),
    g!("🇱🇹", "flag", "Литва", "Lithuania", "lt", "lt"),
    g!("🇫🇮", "flag", "Фінляндія", "Finland", "fi", "fi"),
];

pub static EMOJI_GROUPS: &[GlyphGroup] = &[
    GlyphGroup { icon: "smile", uk: "Смайли та емоції", en: "Smileys & emotion", items: EMOJI_SMILE },
    GlyphGroup { icon: "hand", uk: "Жести й люди", en: "People & gestures", items: EMOJI_HAND },
    GlyphGroup { icon: "leaf", uk: "Тварини та природа", en: "Animals & nature", items: EMOJI_LEAF },
    GlyphGroup { icon: "apple", uk: "Їжа та напої", en: "Food & drink", items: EMOJI_APPLE },
    GlyphGroup { icon: "car", uk: "Подорожі й місця", en: "Travel & places", items: EMOJI_CAR },
    GlyphGroup { icon: "ball", uk: "Заняття й події", en: "Activities", items: EMOJI_BALL },
    GlyphGroup { icon: "bulb", uk: "Предмети", en: "Objects", items: EMOJI_BULB },
    GlyphGroup { icon: "heart", uk: "Серця та знаки", en: "Hearts & signs", items: EMOJI_HEART },
    GlyphGroup { icon: "flag", uk: "Прапори", en: "Flags", items: EMOJI_FLAGS },
];

static SYM_ARROWS: &[GlyphItem] = &[
    g!("→", "arrows", "Стрілка праворуч", "Right arrow", ""),
    g!("←", "arrows", "Стрілка ліворуч", "Left arrow", ""),
    g!("↑", "arrows", "Стрілка вгору", "Up arrow", ""),
    g!("↓", "arrows", "Стрілка вниз", "Down arrow", ""),
    g!("↔", "arrows", "Двобічна стрілка", "Left-right arrow", ""),
    g!("↕", "arrows", "Вертикальна стрілка", "Up-down arrow", ""),
    g!("↗", "arrows", "Стрілка вправо вгору", "Up-right arrow", ""),
    g!("↘", "arrows", "Стрілка вправо вниз", "Down-right arrow", ""),
    g!("↖", "arrows", "Стрілка вліво вгору", "Up-left arrow", ""),
    g!("↙", "arrows", "Стрілка вліво вниз", "Down-left arrow", ""),
    g!("⇒", "arrows", "Подвійна стрілка праворуч", "Right double arrow", ""),
    g!("⇐", "arrows", "Подвійна стрілка ліворуч", "Left double arrow", ""),
    g!("⇔", "arrows", "Подвійна стрілка", "Double arrow", ""),
    g!("↩", "arrows", "Повернення", "Return arrow", ""),
    g!("↪", "arrows", "Перехід", "Hook arrow", ""),
    g!("↻", "arrows", "За годинниковою стрілкою", "Clockwise arrow", ""),
];

static SYM_TYPE: &[GlyphItem] = &[
    g!("—", "type", "Довге тире", "Em dash", ""),
    g!("–", "type", "Коротке тире", "En dash", ""),
    g!("«", "type", "Відкривальні лапки", "Left guillemet", ""),
    g!("»", "type", "Закривальні лапки", "Right guillemet", ""),
    g!("“", "type", "Ліві лапки", "Left double quote", ""),
    g!("”", "type", "Праві лапки", "Right double quote", ""),
    g!("„", "type", "Нижні лапки", "Low double quote", ""),
    g!("’", "type", "Апостроф", "Apostrophe", ""),
    g!("©", "type", "Авторське право", "Copyright", ""),
    g!("™", "type", "Торговельна марка", "Trademark", ""),
    g!("®", "type", "Зареєстрована марка", "Registered", ""),
    g!("•", "type", "Маркер", "Bullet", ""),
    g!("·", "type", "Середня крапка", "Middle dot", ""),
    g!("…", "type", "Три крапки", "Ellipsis", ""),
    g!("§", "type", "Параграф", "Section", ""),
    g!("№", "type", "Номер", "Numero", ""),
];

static SYM_DOLLAR: &[GlyphItem] = &[
    g!("₴", "dollar", "Гривня", "Hryvnia", "грн uah українська"),
    g!("€", "dollar", "Євро", "Euro", "eur"),
    g!("$", "dollar", "Долар", "Dollar", "usd"),
    g!("£", "dollar", "Фунт", "Pound", "gbp"),
    g!("¥", "dollar", "Єна", "Yen", "jpy"),
    g!("₿", "dollar", "Біткоїн", "Bitcoin", "btc"),
    g!("₹", "dollar", "Рупія", "Rupee", ""),
    g!("₩", "dollar", "Вона", "Won", ""),
];

static SYM_MATH: &[GlyphItem] = &[
    g!("±", "math", "Плюс-мінус", "Plus-minus", ""),
    g!("×", "math", "Множення", "Multiply", ""),
    g!("÷", "math", "Ділення", "Divide", ""),
    g!("≈", "math", "Приблизно дорівнює", "Nearly equal", ""),
    g!("≠", "math", "Не дорівнює", "Not equal", ""),
    g!("≤", "math", "Менше або дорівнює", "Less than or equal", ""),
    g!("≥", "math", "Більше або дорівнює", "Greater than or equal", ""),
    g!("∞", "math", "Нескінченність", "Infinity", ""),
    g!("√", "math", "Квадратний корінь", "Square root", ""),
    g!("π", "math", "Пі", "Pi", ""),
    g!("∑", "math", "Сума", "Sum", ""),
    g!("°", "math", "Градус", "Degree", ""),
    g!("²", "math", "Квадрат", "Squared", ""),
    g!("³", "math", "Куб", "Cubed", ""),
    g!("½", "math", "Половина", "Half", ""),
    g!("¼", "math", "Чверть", "Quarter", ""),
];

static SYM_STAR: &[GlyphItem] = &[
    g!("✓", "star", "Галочка", "Check mark", "позначка"),
    g!("✕", "star", "Хрестик", "Cross", ""),
    g!("★", "star", "Зірка", "Star", ""),
    g!("☆", "star", "Контур зірки", "Outlined star", ""),
    g!("⌘", "star", "Команда", "Command", ""),
    g!("⌥", "star", "Опція", "Option", ""),
    g!("⇧", "star", "Перемикання", "Shift", ""),
    g!("⌃", "star", "Керування", "Control", ""),
    g!("●", "star", "Коло", "Circle", ""),
    g!("○", "star", "Контур кола", "Outlined circle", ""),
    g!("◆", "star", "Ромб", "Diamond", ""),
    g!("■", "star", "Квадрат", "Square", ""),
    g!("▲", "star", "Трикутник", "Triangle", ""),
    g!("♥", "star", "Серце", "Heart", ""),
    g!("☐", "star", "Порожній прапорець", "Checkbox", ""),
    g!("☑", "star", "Вибраний прапорець", "Checked box", ""),
];

static SYM_KAOMOJI: &[GlyphItem] = &[
    g!(r"¯\_(ツ)_/¯", "kaomoji", "Знизування плечима", "Shrug", ""),
    g!("(╯°□°)╯︵ ┻━┻", "kaomoji", "Перекинути стіл", "Table flip", ""),
    g!("┬─┬ノ( º _ ºノ)", "kaomoji", "Поставити стіл", "Table back", ""),
    g!("(づ｡◕‿‿◕｡)づ", "kaomoji", "Обійми", "Hug", ""),
    g!("(⌐■_■)", "kaomoji", "Круто", "Cool", ""),
    g!("(≧▽≦)", "kaomoji", "Захват", "Excited", ""),
    g!("(｡♥‿♥｡)", "kaomoji", "Закоханість", "Love", ""),
    g!("(•‿•)", "kaomoji", "Усмішка", "Smile", ""),
    g!("( ͡° ͜ʖ ͡°)", "kaomoji", "Хитра усмішка", "Lenny face", ""),
    g!("(ง'̀-'́)ง", "kaomoji", "Боротьба", "Fight", ""),
    g!("(ﾉ◕ヮ◕)ﾉ*:･ﾟ✧", "kaomoji", "Магія", "Magic", ""),
    g!("(╥﹏╥)", "kaomoji", "Сльози", "Crying", ""),
    g!("ʕ•ᴥ•ʔ", "kaomoji", "Ведмедик", "Bear", ""),
    g!("(=^･ω･^=)", "kaomoji", "Котик", "Cat", ""),
    g!("(￣▽￣)ゞ", "kaomoji", "Вітання", "Salute", ""),
];

pub static SYMBOL_GROUPS: &[GlyphGroup] = &[
    GlyphGroup { icon: "arrows", uk: "Стрілки", en: "Arrows", items: SYM_ARROWS },
    GlyphGroup { icon: "type", uk: "Типографіка", en: "Typography", items: SYM_TYPE },
    GlyphGroup { icon: "dollar", uk: "Валюти", en: "Currencies", items: SYM_DOLLAR },
    GlyphGroup { icon: "math", uk: "Математика", en: "Math", items: SYM_MATH },
    GlyphGroup { icon: "star", uk: "Маркери", en: "Marks", items: SYM_STAR },
    GlyphGroup { icon: "kaomoji", uk: "Каомодзі", en: "Kaomoji", items: SYM_KAOMOJI },
];

pub fn find_glyph(groups: &'static [GlyphGroup], glyph: &str) -> Option<&'static GlyphItem> {
    groups
        .iter()
        .flat_map(|g| g.items.iter())
        .find(|item| item.glyph == glyph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bilingual_search_finds_fire_and_hryvnia() {
        let q_uk = normalize("вогонь");
        let q_en = normalize("fire");
        let fire = find_glyph(EMOJI_GROUPS, "🔥").unwrap();
        assert!(fire.matches(&q_uk, "Тварини та природа", "Animals & nature"));
        assert!(fire.matches(&q_en, "Тварини та природа", "Animals & nature"));

        let q_uah = normalize("грн");
        let uah = find_glyph(SYMBOL_GROUPS, "₴").unwrap();
        assert!(uah.matches(&q_uah, "Валюти", "Currencies"));
    }

    #[test]
    fn flag_has_iso_code_and_real_unicode() {
        let ua = find_glyph(EMOJI_GROUPS, "🇺🇦").unwrap();
        assert_eq!(ua.flag_iso, Some("ua"));
        assert_eq!(ua.unicode_label(Language::Uk), "U+1F1FA U+1F1E6");
    }
}
