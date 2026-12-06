# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

local-ai-hide-code = Скрыть код

local-ai-show-code = Показать код

local-ai-copy-code = Скопировать код

local-ai-this-messages-sign-in-code-is = Код для входа из этого сообщения показан.

local-ai-this-messages-sign-in-code-is-2 = Код для входа из этого сообщения скрыт.

local-ai-code-copied = Код скопирован

local-ai-code-copied-cleared-after = { $minutes ->
        [one] Код скопирован. Он будет удалён из буфера обмена через { $minutes } минуту.
        [few] Код скопирован. Он будет удалён из буфера обмена через { $minutes } минуты.
        [many] Код скопирован. Он будет удалён из буфера обмена через { $minutes } минут.
       *[other] Код скопирован. Он будет удалён из буфера обмена через { $minutes } минуты.
    }

local-ai-code-not-copied = Это не похоже на код для входа, поэтому он не скопирован. Покажите код, чтобы скопировать его самостоятельно.

local-ai-the-code-model-isnt-ready = Модель кодов для входа ещё не готова, поэтому код не удаётся выделить. Покажите код, чтобы скопировать его самостоятельно.

local-ai-picacho-forgot-which-replies-you-chose = Picacho забыл, какие ответы вы выбирали и отклоняли

local-ai-deleted-the = Удалено: { $to_lowercase }

local-ai-try-again = Повторить

local-ai-local-ai = Локальный ИИ

local-ai-turning-this-off-deletes-every-model = Выключение удалит все загруженные модели.

local-ai-features = Функции

local-ai-hide-sign-in-codes = Скрывать коды для входа

local-ai-find-two-factor-verification-and-sign = Показывать коды для входа как { $b }{ $b }{ $b }{ $b }{ $b }{ $b } в темах и уведомлениях. Загрузка { $size }.

local-ai-understand-typed-dates = Понимать введённые даты

local-ai-type-when-to-snooze-a-message = Откладывайте сообщения или отправляйте позже, написав, например, «завтра в 6». Загрузка { $size }.

local-ai-find-tracking-numbers = Находить номера отслеживания

local-ai-confirm-the-tracking-numbers-found-in = Надёжнее распознавать номера отслеживания. Загрузка { $size }.

local-ai-suggest-replies = Предлагать ответы

local-ai-offer-a-few-short-replies-under = Предлагать короткие ответы под полученными письмами. Загрузка { $size }.

local-ai-picacho-remembers-which-suggested-replies-you = Picacho запоминает выбранные вами предложенные ответы.

local-ai-picacho-remembers-which-suggested-replies-you-2 = Picacho запоминает выбранные вами предложенные ответы и те, которые вы отклонили: { $hidden }.

local-ai-forget = Забыть

local-ai-models = Модели

local-ai-on-this-computer = { $size } на этом устройстве.

local-ai-installing = Установка…

local-ai-downloading-of = Загрузка… { $percent }% из { $size }

local-ai-installed = Установлено · { $size }

local-ai-not-installed-download = Не установлено · загрузка { $size }

local-ai-used-by = { $detail } · Используется: { $features }

local-ai-delete-model = @Удалить модель

local-ai-delete-the = Удалить { $model } ({ $size })?

local-ai-deleting-it-turns-off-these-features = { $count ->
        [1] Удаление отключит эту функцию:
       *[other] Удаление отключит эти функции:
    }

local-ai-turning-the-feature-on-again-downloads = При повторном включении функции модель будет загружена снова.

local-ai-cancel = Отмена

local-ai-delete = Удалить

local-ai-delete-model-2 = Удалить модель

local-ai-mb = { $mb } МБ

local-ai-sort-the-inbox = Сортировать входящие

local-ai-sort-the-inbox-caption = Модель размером { $size } читает отправителя, тему и начало каждого сообщения, чтобы выбрать категорию входящих там, где правила не уверены, и учится на почте, которую вы перемещаете

local-ai-picacho-learned-from-messages-you-moved = { $count ->
        [one] Picacho научился на { $count } сообщении, которое вы переместили в другую категорию.
        [few] Picacho научился на { $count } сообщениях, которые вы переместили в другую категорию.
        [many] Picacho научился на { $count } сообщениях, которые вы переместили в другую категорию.
       *[other] Picacho научился на { $count } сообщения, которые вы переместили в другую категорию.
    }

local-ai-picacho-forgot-how-you-sorted = Picacho забыл то, чему научился на перемещённой вами почте.

local-ai-translation = Перевод

local-ai-ocr-text-in-pictures = Текст на изображениях

local-ai-ocr-read-text-in-pictures = Распознавать текст на изображениях и сканах

local-ai-ocr-read-text-in-pictures-caption = Вложения-изображения и PDF-сканы распознаются программой Tesseract на этом компьютере, чтобы поиск находил их слова. Ничего не загружается и ничего не покидает компьютер; почта, уже находящаяся здесь, распознаётся в фоне.

local-ai-ocr-looking = Поиск Tesseract…

local-ai-ocr-found = Tesseract { $version }, распознаёт: { $languages }.

local-ai-ocr-not-found = Tesseract не установлен. Установите его через менеджер пакетов (tesseract-ocr), Homebrew (brew install tesseract) или установщик для Windows, затем перезапустите Picacho либо укажите программу в { $variable }.

local-ai-semantic-search = Поиск по смыслу

local-ai-semantic-search-caption = Модель размером { $size } находит почту по тому, что вы ищете, а не только по словам из неё: «подтверждение рейса прошлой осенью» найдёт бронь авиакомпании за октябрь. Тема и текст каждого сообщения читаются один раз, в фоне

local-ai-semantic-ready = { $count ->
        [one] { $shown } сообщение можно найти по смыслу.
        [few] Все { $shown } сообщения можно найти по смыслу.
        [many] Все { $shown } сообщений можно найти по смыслу.
       *[other] Все { $shown } сообщения можно найти по смыслу.
    }

local-ai-semantic-indexing = Чтение сообщений для поиска по смыслу: { $done } из { $shown }…

# The group's heading
local-ai-writing-help = Помощь в письме

local-ai-writing-help-me-write = Помогать писать

local-ai-writing-help-me-write-caption = В редакторе предлагает ответы, разворачивает заметки в целое сообщение, меняет тон черновика и проверяет его. Работает на этом устройстве: ничего из написанного никуда не отправляется и не сохраняется. Ничего не запускается, пока вы не попросите.

local-ai-writing-who = Кто помогает

local-ai-writing-checking = Проверяю, что есть на этом устройстве…

# $service: "Apple Foundation Models", "Gemini Nano", "Qwen3 1.7B"; $language: a language's name
local-ai-writing-ready = { $service } помогает писать на языке: { $language }.

# $model: "Qwen3 1.7B"; $language: a language's name
local-ai-writing-plan-download = Загрузите { $model } ниже, чтобы получить помощь в письме на языке: { $language }.

local-ai-writing-unavailable = На этом устройстве нечем помочь писать на языке: { $language }.

local-ai-writing-replies-on-open = Предлагать ответы при начале ответа

local-ai-writing-replies-on-open-caption = Когда вы отвечаете на сообщение и ещё ничего не написали, предлагает несколько коротких ответов. Каждое предложение запускает модель на этом устройстве.
