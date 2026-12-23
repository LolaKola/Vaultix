// Локальный безопасный каталог: идентификаторы Lucide сопоставляются только с доверенными SVG path.
export type IconCatalogItem = {
  id: string;
  label: string;
  category: string;
  keywords: string;
  kind: "emoji" | "lucide";
};

export type LucideIconDefinition = {
  label: string;
  paths: string[];
};

const emojiGroup = (
  category: string,
  entries: Array<[string, string, string]>
): IconCatalogItem[] => entries.map(([id, label, keywords]) => ({
  id, label, category, keywords, kind: "emoji"
}));

export const EMOJI_ICON_ITEMS: IconCatalogItem[] = [
  ...emojiGroup("Аккаунты", [
    ["🌐","Интернет","internet web website browser globe сеть сайт"],
    ["🔐","Защищённый аккаунт","password пароль vault secure защита"],
    ["🔑","Ключ","key ключ access доступ"],
    ["📧","Электронная почта","email почта mail"],
    ["🗝️","Старинный ключ","key ключ"],
    ["🛡️","Защита","security shield безопасность защита"],
    ["👤","Пользователь","user профиль account"],
    ["🪪","Документ личности","identity паспорт документ"],
    ["👥","Пользователи","users команда группа"],
    ["🆔","ID","identifier идентификатор"],
    ["📨","Входящие","inbox входящие сообщения"],
    ["✉️","Письмо","mail письмо"]
  ]),
  ...emojiGroup("Финансы", [
    ["💳","Банковская карта","card карта payment платеж"],
    ["🏦","Банк","bank банк"],
    ["💰","Деньги","money деньги cash наличные"],
    ["💵","Доллары","dollar usd валюта"],
    ["🪙","Монета","coin монета"],
    ["📈","Рост","chart рост инвестиции"],
    ["🧾","Чек","receipt чек"],
    ["💎","Ценность","diamond ценность"],
    ["💶","Евро","euro eur валюта"],
    ["💷","Фунты","pound gbp валюта"],
    ["💴","Йены","yen jpy валюта"],
    ["💸","Расходы","expenses траты"]
  ]),
  ...emojiGroup("Устройства", [
    ["📱","Телефон","phone телефон mobile мобильный"],
    ["🖥️","Компьютер","desktop монитор pc компьютер"],
    ["💻","Ноутбук","laptop ноутбук computer компьютер"],
    ["⌚","Часы","watch wearable часы"],
    ["📡","Сеть","network wifi сеть"],
    ["🖨️","Принтер","printer принтер"],
    ["🎧","Наушники","headphones аудио"],
    ["📷","Камера","camera фото"],
    ["📺","Телевизор","tv телевизор"],
    ["🕹️","Контроллер","controller game"],
    ["⌨️","Клавиатура","keyboard клавиатура"],
    ["🖱️","Мышь","mouse мышь"],
    ["💾","Дискета","disk storage"],
    ["🔋","Батарея","battery питание"],
    ["🔌","Питание","power зарядка"]
  ]),
  ...emojiGroup("Работа", [
    ["💼","Работа","work работа briefcase"],
    ["📁","Папка","folder папка files файлы"],
    ["📝","Заметка","note заметка"],
    ["📊","Отчёт","report статистика"],
    ["📚","Документы","documents книги"],
    ["📌","Закреплено","pin закрепить"],
    ["🗂️","Архив","archive архив"],
    ["📎","Вложение","attachment файл"],
    ["📋","Список","clipboard список"],
    ["📆","Календарь","calendar календарь"],
    ["🗓️","Расписание","schedule план"],
    ["🖊️","Ручка","pen ручка"]
  ]),
  ...emojiGroup("Сервисы", [
    ["☁️","Облако","cloud облако storage хранилище"],
    ["🛒","Магазин","shop магазин cart покупки"],
    ["🎮","Игры","games игры"],
    ["🎵","Музыка","music музыка audio аудио"],
    ["🏠","Дом","home дом"],
    ["🚀","Запуск","launch запуск"],
    ["🔧","Инструменты","tools инструменты"],
    ["🌍","Мир","world глобус"],
    ["🧭","Навигация","navigation компас"],
    ["🗺️","Карта","map карта"],
    ["📦","Посылка","package доставка"],
    ["🚚","Доставка","delivery доставка"]
  ]),
  ...emojiGroup("Безопасность", [
    ["🔒","Закрытый замок","lock закрыто"],
    ["🔓","Открытый замок","unlock открыто"],
    ["🚨","Тревога","alert тревога"],
    ["⚠️","Предупреждение","warning предупреждение"],
    ["🧯","Защита от угроз","safety защита"],
    ["🕶️","Приватность","privacy приватность"],
    ["🧬","Биометрия","biometric биометрия"],
    ["🧿","Оберег","protection защита"],
    ["🔏","Защищённый замок","secure lock"],
    ["🔍","Проверка","search inspect поиск"]
  ]),
  ...emojiGroup("Разработка", [
    ["🧑‍💻","Разработчик","developer разработчик programmer"],
    ["👨‍💻","Программист","programmer программист"],
    ["👩‍💻","Инженер","engineer инженер"],
    ["🐛","Ошибка","bug ошибка debug отладка"],
    ["⚙️","Настройки","settings настройки config конфигурация"],
    ["🧩","Компонент","component плагин модуль"],
    ["🛠️","Разработка","development инструменты"],
    ["🧪","Тестирование","testing тест"],
    ["🗜️","Архиватор","compress архив"],
    ["🔗","Ссылка","link url ссылка"],
    ["🧠","Логика","logic интеллект"]
  ]),
  ...emojiGroup("Медиа", [
    ["🎬","Видео","video видео кино"],
    ["📸","Фотография","photo фотография"],
    ["🎥","Видеокамера","camcorder камера"],
    ["🖼️","Изображение","image изображение"],
    ["🎨","Дизайн","design дизайн"],
    ["🎤","Микрофон","microphone микрофон"],
    ["🎹","Пианино","piano музыка"],
    ["🎸","Гитара","guitar музыка"],
    ["📻","Радио","radio радио"],
    ["🎙️","Запись звука","recording звук"],
    ["🎞️","Киноплёнка","film кино"]
  ]),
  ...emojiGroup("Прочее", [
    ["⭐","Избранное","favorite избранное star звезда"],
    ["❤️","Избранное сердце","heart сердце"],
    ["⚡","Молния","lightning энергия"],
    ["🔥","Популярное","hot популярное"],
    ["🎯","Цель","target цель"],
    ["🔔","Уведомление","notification уведомление bell"],
    ["🌟","Звезда","star звезда"],
    ["💡","Идея","idea идея"],
    ["🎁","Подарок","gift подарок"],
    ["🏆","Награда","award награда"],
    ["☕","Кофе","coffee кофе"],
    ["🌈","Цвет","rainbow цвет"],
    ["🌙","Ночь","moon ночь"],
    ["☀️","День","sun солнце"],
    ["🍀","Удача","luck удача"],
    ["🐾","Животные","pet animal животные"]
  ])
];

export const LUCIDE_ICON_DEFINITIONS: Record<string, LucideIconDefinition> = {
  "lucide:lock": { label: "Lock", paths: ["M5 11h14v10H5z","M8 11V7a4 4 0 0 1 8 0v4"] },
  "lucide:lock-keyhole": { label: "Lock Keyhole", paths: ["M5 11h14v10H5z","M8 11V7a4 4 0 0 1 8 0v4","M12 15v2"] },
  "lucide:key-round": { label: "Key Round", paths: ["M7.5 14a4.5 4.5 0 1 1 3.9-2.25L21 11.75V16h-3v3h-3v-3h-2.1A4.5 4.5 0 0 1 7.5 14Z","M7.5 9.5h.01"] },
  "lucide:shield-check": { label: "Shield Check", paths: ["M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z","m9 12 2 2 4-4"] },
  "lucide:shield": { label: "Shield", paths: ["M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z"] },
  "lucide:user-round": { label: "User Round", paths: ["M18 20a6 6 0 0 0-12 0","M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z"] },
  "lucide:users-round": { label: "Users Round", paths: ["M16 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2","M10 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z","M20 21v-2a4 4 0 0 0-3-3.87","M16 3.13a4 4 0 0 1 0 7.75"] },
  "lucide:mail": { label: "Mail", paths: ["M4 4h16v16H4z","m22 6-10 7L2 6"] },
  "lucide:globe": { label: "Globe", paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Z","M2 12h20","M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z"] },
  "lucide:credit-card": { label: "Credit Card", paths: ["M2 5h20v14H2z","M2 10h20","M6 15h3"] },
  "lucide:wallet": { label: "Wallet", paths: ["M20 8V5a2 2 0 0 0-2-2H5a3 3 0 0 0 0 6h15v11H5a3 3 0 0 1-3-3V6","M20 12h-5a2 2 0 0 0 0 4h5","M16 14h.01"] },
  "lucide:landmark": { label: "Landmark", paths: ["m3 10 9-7 9 7","M4 10h16","M5 10v9","M9 10v9","M15 10v9","M19 10v9","M3 21h18"] },
  "lucide:smartphone": { label: "Smartphone", paths: ["M5 2h14v20H5z","M11 18h2"] },
  "lucide:laptop": { label: "Laptop", paths: ["M4 5h16v11H4z","M2 20h20l-2-4H4z"] },
  "lucide:monitor": { label: "Monitor", paths: ["M3 4h18v13H3z","M8 21h8","M12 17v4"] },
  "lucide:server": { label: "Server", paths: ["M4 4h16v6H4z","M4 14h16v6H4z","M8 7h.01","M8 17h.01","M12 7h4","M12 17h4"] },
  "lucide:folder": { label: "Folder", paths: ["M3 5h6l2 2h10v12H3z"] },
  "lucide:briefcase-business": { label: "Briefcase Business", paths: ["M3 7h18v14H3z","M8 7V4h8v3","M3 12h18","M10 12v2h4v-2"] },
  "lucide:cloud": { label: "Cloud", paths: ["M20 16.2A4.5 4.5 0 0 0 18 7.5a6 6 0 0 0-11.7 1.8A4 4 0 0 0 7 17h11"] },
  "lucide:shopping-cart": { label: "Shopping Cart", paths: ["M3 3h2l2.4 12.4a2 2 0 0 0 2 1.6h8.8a2 2 0 0 0 2-1.6L22 7H6","M10 21h.01","M18 21h.01"] },
  "lucide:gamepad-2": { label: "Gamepad 2", paths: ["M6 11h4","M8 9v4","M16 10h.01","M18 12h.01","M7 6h10a4 4 0 0 1 3.9 3.1l1 5a3 3 0 0 1-5.1 2.7L14 15H10l-2.8 1.8a3 3 0 0 1-5.1-2.7l1-5A4 4 0 0 1 7 6Z"] },
  "lucide:code-2": { label: "Code 2", paths: ["m16 18 6-6-6-6","m8 6-6 6 6 6","m14 4-4 16"] },
  "lucide:bug": { label: "Bug", paths: ["m8 8 1-2h6l1 2","M9 6V4h6v2","M3 13h18","M5 8 3 6","M19 8l2-2","M5 18l-2 2","M19 18l2 2","M12 8v13","M8 8h8a4 4 0 0 1 4 4v5a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4v-5a4 4 0 0 1 4-4Z"] },
  "lucide:settings": { label: "Settings", paths: ["M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z","M19.4 15a1.7 1.7 0 0 0 .34 1.88l.06.06-1.7 2.94-.08-.03a1.7 1.7 0 0 0-1.8.25l-.07.05h-3.4l-.07-.05a1.7 1.7 0 0 0-1.8-.25l-.08.03-1.7-2.94.06-.06A1.7 1.7 0 0 0 7.5 15l-.03-.08v-3.4l.03-.08a1.7 1.7 0 0 0-.34-1.88l-.06-.06 1.7-2.94.08.03a1.7 1.7 0 0 0 1.8-.25l.07-.05h3.4l.07.05a1.7 1.7 0 0 0 1.8.25l.08-.03 1.7 2.94-.06.06A1.7 1.7 0 0 0 19.4 12l.03.08v3.4Z"] },
  "lucide:wrench": { label: "Wrench", paths: ["M14.7 6.3a5 5 0 0 0-6.4 6.4L3 18a2 2 0 0 0 3 3l5.3-5.3a5 5 0 0 0 6.4-6.4L14 13l-3-3 3.7-3.7Z"] },
  "lucide:music": { label: "Music", paths: ["M9 18V5l12-2v13","M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z","M21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z"] },
  "lucide:camera": { label: "Camera", paths: ["M14 5 15.5 7H20v13H4V7h4.5L10 5z","M12 17a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z"] },
  "lucide:heart": { label: "Heart", paths: ["M20.8 4.6a5.5 5.5 0 0 0-7.8 0L12 5.7l-1.1-1.1a5.5 5.5 0 0 0-7.8 7.8l1.1 1.1L12 21l7.8-7.5 1.1-1.1a5.5 5.5 0 0 0-.1-7.8Z"] },
  "lucide:star": { label: "Star", paths: ["m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"] },
  "lucide:bell": { label: "Bell", paths: ["M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9","M10 21h4"] },
  "lucide:calendar": { label: "Calendar", paths: ["M4 5h16v16H4z","M16 3v4","M8 3v4","M4 10h16"] },
  "lucide:map-pin": { label: "Map Pin", paths: ["M20 10c0 5-8 12-8 12S4 15 4 10a8 8 0 1 1 16 0Z","M12 10a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z"] },
  "lucide:rocket": { label: "Rocket", paths: ["M4.5 16.5c-1.5 1.3-2 4.5-2 4.5s3.2-.5 4.5-2","M12 15l-3-3a22 22 0 0 1 2-5 12 12 0 0 1 9-4c0 7-3 11-9 12Z","M9 12H5l-2 3h6","M12 15v4l3 2 3-6"] },
  "lucide:database": { label: "Database", paths: ["M12 3c5 0 9 1.3 9 3s-4 3-9 3-9-1.3-9-3 4-3 9-3Z","M3 6v12c0 1.7 4 3 9 3s9-1.3 9-3V6","M3 12c0 1.7 4 3 9 3s9-1.3 9-3"] },
  "lucide:terminal": { label: "Terminal", paths: ["M4 17l6-6-6-6","M12 19h8"] },
  "lucide:package": { label: "Package", paths: ["m12 3 9 5-9 5-9-5 9-5Z","M3 8v9l9 5 9-5V8","M12 13v9","m7.5 5.5 9 5"] },
  "lucide:globe-2": { label: "Globe 2", paths: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Z","M2 12h20","M12 2c3 3 4 6 4 10s-1 7-4 10c-3-3-4-6-4-10s1-7 4-10Z"] },
  "lucide:zap": { label: "Zap", paths: ["m13 2-3 9h7L9 22l2-9H4l9-11Z"] },
  "lucide:shield-alert": { label: "Shield Alert", paths: ["M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z","M12 8v4","M12 16h.01"] }
};

export const LUCIDE_ICON_ITEMS: IconCatalogItem[] = Object.entries(LUCIDE_ICON_DEFINITIONS).map(([id, definition]) => ({
  id,
  label: definition.label,
  category: "Lucide",
  keywords: `${definition.label} lucide vector svg icon`.toLocaleLowerCase(),
  kind: "lucide"
}));

export const BUILT_IN_ICON_ITEMS: IconCatalogItem[] = [
  ...EMOJI_ICON_ITEMS,
  ...LUCIDE_ICON_ITEMS
];

export const ICON_CATEGORIES = [
  "Все", "Lucide", "Аккаунты", "Финансы", "Устройства", "Работа",
  "Сервисы", "Безопасность", "Разработка", "Медиа", "Прочее"
];

export function getLucideIcon(iconId: string): LucideIconDefinition | undefined {
  return LUCIDE_ICON_DEFINITIONS[iconId];
}

export function isSupportedIconId(iconId: string): boolean {
  return BUILT_IN_ICON_ITEMS.some((item) => item.id === iconId);
}
