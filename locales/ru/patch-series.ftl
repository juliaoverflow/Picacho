patch-series-title = Отправить патчи

patch-series-palette = Отправить патчи…

patch-series-palette-keywords = git send-email format-patch патч серия сопроводительное письмо

patch-series-explained = Каждый патч уходит отдельным письмом, с номером и в цепочке под первым, как их отправляет git send-email.

patch-series-choose-files = Выбрать файлы патчей…

patch-series-choose-repository = Выбрать репозиторий…

patch-series-choose-repository-first = Сначала выберите репозиторий.

patch-series-range = Коммиты

patch-series-range-placeholder = origin/main.. или -3

patch-series-load = Загрузить

patch-series-reading = Чтение патчей…

patch-series-from = От { $address }

patch-series-to = Кому

patch-series-to-placeholder = Адреса через запятую

patch-series-cc = Копия

patch-series-cc-placeholder = Адреса через запятую

patch-series-answer = В ответ на «{ $subject }»

patch-series-answer-caption = Помещает серию в цепочку этого письма, например сопроводительного письма прошлой версии.

patch-series-prefix = Префикс

patch-series-version = Версия

patch-series-cover = Сопроводительное письмо

patch-series-cover-caption = Уходит первым и представляет серию.

patch-series-cover-subject = Тема сопроводительного письма

patch-series-cover-placeholder = Что делает серия и зачем

patch-series-count =
    { $count ->
        [one] { $count } патч
        [few] { $count } патча
        [many] { $count } патчей
       *[other] { $count } патча
    }

patch-series-send =
    { $count ->
        [one] Отправить { $count } письмо
        [few] Отправить { $count } письма
        [many] Отправить { $count } писем
       *[other] Отправить { $count } письма
    }

patch-series-sending = Отправка…

patch-series-sent =
    { $count ->
        [one] Отправлено { $count } письмо.
        [few] Отправлено { $count } письма.
        [many] Отправлено { $count } писем.
       *[other] Отправлено { $count } письма.
    }

patch-series-stopped =
    { $sent ->
        [0] Ничего не отправлено: { $error }
       *[other] Остановлено после { $sent } из { $count }: { $error }
    }

patch-series-no-account = Добавьте учётную запись, с которой отправлять патчи.

patch-series-nothing-to-send = Сначала выберите патчи для отправки.

patch-series-add-recipient = Добавьте хотя бы один адрес в поле «Кому».

patch-series-version-invalid = Версия должна быть числом от 1.

patch-series-cover-needs-subject = Укажите тему сопроводительного письма.

patch-series-not-a-patch = Это не патчи из git format-patch.

patch-series-file-not-a-patch = { $name } — не патч из git format-patch.

patch-series-not-utf8 = Патчи — не текст в UTF-8.

patch-series-file-not-utf8 = { $name } — не текст в UTF-8.

patch-series-cant-read = Не удаётся прочитать { $name }.

patch-series-too-large = Патчи слишком велики для отправки.

patch-series-too-many = В серии может быть не больше { $most } патчей.

patch-series-range-invalid = Введите коммиты так, как их принимает Git, например origin/main.. или -3.

patch-series-range-empty = В этом диапазоне нет коммитов.

patch-series-not-a-repository = Не удаётся открыть эту папку.

patch-series-no-git = Git не установлен, или Picacho не может его найти.

patch-series-git-failed = Не удалось запустить Git.

patch-series-git-too-long = Git работал слишком долго и был остановлен.

patch-series-git-said = Git не смог записать патчи: { $error }

patch-series-sending-soon =
    { $count ->
        [one] Отправка { $count } письма…
        [few] Отправка { $count } писем…
        [many] Отправка { $count } писем…
       *[other] Отправка { $count } письма…
    }

patch-series-canceled = Патчи не отправлены.

patch-series-send-rest =
    { $count ->
        [one] Отправить оставшееся { $count }
        [few] Отправить оставшиеся { $count }
        [many] Отправить оставшиеся { $count }
       *[other] Отправить оставшиеся { $count }
    }

patch-series-partly-sent = Отправлено { $sent } из { $count }. «Отправить» продолжит с остальными в том виде, в каком они были созданы, в той же цепочке.

patch-series-sign = Подписывать каждый патч

patch-series-sign-caption = Подпись ключом OpenPGP или сертификатом S/MIME, во вложении, которое git am пропускает.
