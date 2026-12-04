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

print-too-many-pages = Слишком много страниц: то, что не помещается в 1000 страниц (или 200 для одного сообщения), опускается.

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
