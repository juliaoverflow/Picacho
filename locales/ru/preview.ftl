# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

preview-view = Просмотр
preview-pages = Страницы
preview-text = Текст
preview-table = Таблица
preview-source = Исходный код
preview-zoom-out = Уменьшить
preview-zoom-in = Увеличить
preview-fit = По ширине
preview-wrap = Переносить строки
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } страница
        [few] PDF · { $pages } страницы
        [many] PDF · { $pages } страниц
       *[other] PDF · { $pages } страницы
    }
preview-summary-table = { $rows ->
        [one] { $rows } строка
        [few] { $rows } строки
        [many] { $rows } строк
       *[other] { $rows } строки
    } × { $columns ->
        [one] { $columns } столбец
        [few] { $columns } столбца
        [many] { $columns } столбцов
       *[other] { $columns } столбца
    }
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } строка
        [few] { $lines } строки
        [many] { $lines } строк
       *[other] { $lines } строки
    }
preview-summary-document = Текст, прочитанный из документа (без его оформления)
preview-pdf-no-pages = { $error } Вместо них показан его текст.
preview-more-pages = { $count ->
        [one] Ещё { $count } страница не показана.
        [few] Ещё { $count } страницы не показаны.
        [many] Ещё { $count } страниц не показано.
       *[other] Ещё { $count } страницы не показаны.
    }
preview-truncated = Это длинный файл: показано только его начало.
preview-bidi = { $count ->
        [one] В этом тексте есть { $count } символ, меняющий порядок показа текста. Он показан своим кодом (например, ⟨U+202E⟩), чтобы не мог замаскировать текст.
        [few] В этом тексте есть { $count } символа, меняющих порядок показа текста. Они показаны своими кодами (например, ⟨U+202E⟩), чтобы не могли замаскировать текст.
        [many] В этом тексте есть { $count } символов, меняющих порядок показа текста. Они показаны своими кодами (например, ⟨U+202E⟩), чтобы не могли замаскировать текст.
       *[other] В этом тексте есть { $count } символа, меняющих порядок показа текста. Они показаны своими кодами (например, ⟨U+202E⟩), чтобы не могли замаскировать текст.
    }
preview-loading = Открывается { $name }…
preview-pdf-text-loading = Чтение текста PDF…
preview-page-of = Страница { $page } из { $count }
preview-read-only = Просмотр только для чтения: ничего из этого файла не запускается, и ничего, на что он ссылается, не загружается.
preview-copy-text = Копировать текст
preview-copied = Текст скопирован в буфер обмена.
preview-open-elsewhere = Открыть в другом приложении
preview-file-too-large = Этот файл слишком велик для просмотра. Откройте его в другом приложении или сохраните.
preview-not-text = Этот файл не текстовый, поэтому его нельзя показать как текст.
preview-no-text = Не удалось прочитать текст из этого файла.
preview-pdf-invalid = Это не PDF, который Picacho может прочитать, или он повреждён.
preview-pdf-encrypted = Этот PDF защищён паролем, поэтому его страницы нельзя показать.
preview-pdf-no-such-page = Этой страницы нет в PDF.
preview-pdf-page-size-invalid = Размер этой страницы недопустим.
preview-pdf-page-unreadable = Не удалось нарисовать эту страницу.
preview-pdf-too-slow = Эта страница рисовалась слишком долго, поэтому рисование остановлено.
preview-pdf-renderer-stopped = Не удалось нарисовать страницы PDF: рисование остановилось, возможно, потому что файлу нужно слишком много памяти.

preview-document = Документ
preview-summary-word = { $blocks ->
        [one] Документ · { $blocks } абзац
        [few] Документ · { $blocks } абзаца
        [many] Документ · { $blocks } абзацев
       *[other] Документ · { $blocks } абзаца
    }
preview-summary-sheets = { $sheets ->
        [one] { $sheets } лист
        [few] { $sheets } листа
        [many] { $sheets } листов
       *[other] { $sheets } листа
    }
preview-sheet-number = Лист { $n }
preview-pdf-encrypted-ask = Этот PDF защищён паролем. Введите его, чтобы показать страницы и текст.
preview-pdf-password = Пароль
preview-pdf-unlock = Открыть
preview-pdf-wrong-password = Этот пароль не открывает этот PDF.
preview-pdf-password-kept = Пароль используется только чтобы открыть этот PDF здесь и забывается, когда просмотр закрывается.
preview-pdf-unsupported-encryption = Этот PDF зашифрован способом, который Picacho не может прочитать.
preview-pdf-text-progress = Чтение текста PDF: страница { $page } из { $count }…
preview-pdf-no-text = В этом PDF нет текста, который можно прочитать: его страницы, возможно, изображения (скан).

preview-server-couldnt-convert = Почтовый сервер не смог преобразовать этот файл для предпросмотра.
