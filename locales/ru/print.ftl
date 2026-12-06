# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

print-preview-title = Предварительный просмотр печати

print-paper = Бумага

print-paper-automatic = Автоматически

print-paper-letter = Letter

print-paper-legal = Legal

print-orientation = Ориентация

print-portrait = Книжная

print-landscape = Альбомная

print-margins = Поля

print-margins-narrow = Узкие

print-margins-normal = Обычные

print-margins-wide = Широкие

print-scale = Масштаб

print-headers = Заголовки

print-header-full = Полные

print-header-compact = Краткие

print-header-none = Нет

print-footer = Нижний колонтитул

print-page-numbers = Номера страниц

print-title-and-date = Название и дата печати

print-messages = Сообщения

print-each-on-a-new-page = Начинать каждое сообщение с новой страницы

print-page-of = Страница { $page } из { $count }

print-messages-title = { $count ->
        [one] { $count } сообщение
        [few] { $count } сообщения
        [many] { $count } сообщений
       *[other] { $count } сообщения
    }

print-message-count = { $count ->
        [one] { $count } сообщение
        [few] { $count } сообщения
        [many] { $count } сообщений
       *[other] { $count } сообщения
    }

print-summary = { $count ->
        [one] { $count } сообщение
        [few] { $count } сообщения
        [many] { $count } сообщений
       *[other] { $count } сообщения
    } · { $pages ->
        [one] { $pages } страница
        [few] { $pages } страницы
        [many] { $pages } страниц
       *[other] { $pages } страницы
    }

print-laying-out = Вёрстка страниц…

print-updating = Обновление…

print-more-pages-not-shown = { $count ->
        [one] Ещё { $count } страница будет напечатана, но здесь не показана
        [few] Ещё { $count } страницы будут напечатаны, но здесь не показаны
        [many] Ещё { $count } страниц будет напечатано, но здесь не показано
       *[other] Ещё { $count } страницы будут напечатаны, но здесь не показаны
    }

print-too-many-pages = Слишком много страниц: то, что не помещается в 5000 страниц (или 500 для одного сообщения), опускается, и на страницах это указано.

print-nothing-to-print = Печатать нечего.

print-save-as = Сохранить как

print-text = Текст

print-print = Печать…

print-save-as-html = Сохранить как HTML…

print-save-as-text = Сохранить как текст…

print-print-selected = Печать выбранных сообщений

print-select-messages-to-print = Сначала выберите сообщения для печати.

print-only-the-first = { $count ->
        [1] За один раз печатается только первое сообщение.
        [one] За один раз печатаются только первые { $count } сообщение.
        [few] За один раз печатаются только первые { $count } сообщения.
        [many] За один раз печатаются только первые { $count } сообщений.
       *[other] За один раз печатаются только первые { $count } сообщения.
    }

print-some-couldnt-be-read = { $count ->
        [one] { $count } сообщение не удалось загрузить целиком: вместо него печатается его просмотр.
        [few] { $count } сообщения не удалось загрузить целиком: вместо них печатаются их просмотры.
        [many] { $count } сообщений не удалось загрузить целиком: вместо них печатаются их просмотры.
       *[other] { $count } сообщения не удалось загрузить целиком: вместо них печатаются их просмотры.
    }

print-saving = Сохранение…

print-saved-as-html = Сохранено как HTML

print-saved-as-text = Сохранено как текст

print-couldnt-save = Не удалось сохранить файл: { $e }

print-conversation-title = { $subject } ({ $count ->
        [one] { $count } сообщение
        [few] { $count } сообщения
        [many] { $count } сообщений
       *[other] { $count } сообщения
    })

print-print-conversation = Напечатать переписку…

print-save-conversation-as-pdf = Сохранить переписку как PDF…

print-message-id = Message-ID

print-message-of = Сообщение { $number } из { $count }

print-only-the-preview = Напечатан только предпросмотр этого сообщения: его не удалось загрузить полностью.

print-date-span = { $first } – { $last }

print-people = Участники: { $people }

print-people-and-more = Участники: { $people } и ещё { $count }

print-printed-on = Напечатано { $date }

print-subject = Тема

print-page = Страница

print-contents = Содержание

print-contents-page = Начинать со страницы содержания

print-archival = Архивный PDF (PDF/A-2b) при сохранении

print-message-cut-short = Это сообщение не помещается в наибольшее число страниц, печатаемых для одного сообщения: остальное опущено.

print-messages-left-out = { $count ->
        [one] Ещё { $count } сообщение не напечатано: за один раз печатается не больше { $pages } страниц.
        [few] Ещё { $count } сообщения не напечатаны: за один раз печатается не больше { $pages } страниц.
        [many] Ещё { $count } сообщений не напечатано: за один раз печатается не больше { $pages } страниц.
       *[other] Ещё { $count } сообщения не напечатаны: за один раз печатается не больше { $pages } страниц.
    }

print-laying-out-messages = Вёрстка сообщения { $done } из { $count }…

print-progress = Подготовка сообщения { $done } из { $count }…

print-saved-not-archival = Сохранено как PDF; сделать его архивным (PDF/A) не удалось, поэтому это обычный PDF.

print-finding-conversation = Поиск остальной переписки…

print-conversation-not-completed = Не удалось связаться с сервером: включены только сообщения переписки, которые есть на этом устройстве.

print-saved-archival-outlined = Сохранено как архивный PDF (PDF/A). Часть текста нарисована фигурами, поэтому по ней нельзя искать: шрифт этого текста не разрешает встраивание.
