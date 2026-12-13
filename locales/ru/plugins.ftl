# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

plugins-title = Плагины
plugins-intro = Плагины добавляют вкладку рядом с письмом, значки к письмам и кнопки в окно создания письма. Каждый работает изолированно от ваших файлов и приложений и получает только то, что запрашивает ниже.
plugins-none = Плагинов пока нет. Установите плагин из его файла .zip или положите его папку в { $path }.
plugins-none-phone = Плагинов пока нет. Установите плагин из его файла .zip.
plugins-install = Установить плагин…
plugins-show-folder = Показать папку
plugins-installed = Плагин { $name } установлен. Разрешите его ниже, чтобы пользоваться им.
plugins-problems = Не установлены
plugins-cant-read = { $id }: { $why }
plugins-adds = Добавляет { $slots }.
plugins-adds-panel = вкладку рядом с письмами
plugins-adds-badges = значки на письмах
plugins-adds-buttons = { $count ->
        [one] { $count } кнопку в окне письма
        [few] { $count } кнопки в окне письма
        [many] { $count } кнопок в окне письма
       *[other] { $count } кнопки в окне письма
    }
plugins-newer-manifest = Сделан для более новой версии Picacho (версия манифеста { $version }).
plugins-needs-newer-picacho = Нужен Picacho { $version } или новее.
plugins-adds-rules = { $count ->
        [one] { $count } действие для правил
        [few] { $count } действия для правил
        [many] { $count } действий для правил
       *[other] { $count } действия для правил
    }
plugins-optional = Необязательно
plugins-ask-title = Разрешить { $name } больше?
plugins-ask-body = Он просит: { $asks }.
plugins-ask-allow = Разрешить
plugins-version = Версия { $version }.
plugins-by = Автор: { $author }.
plugins-version-by = Версия { $version }, автор: { $author }.
plugins-changed = Плагин обновился или запрашивает больше с тех пор, как вы его разрешили. Разрешите его снова, чтобы пользоваться им.
plugins-permissions = Разрешения
plugins-asks-nothing = Ничего сверх того, что он добавляет.
plugins-sees-envelope = Видеть отправителей и получателей писем, их темы и даты
plugins-reads-text = Читать текст открытого письма
plugins-reads-draft = Читать то, что вы пишете, когда нажимаете его кнопки
plugins-writes-mark = Отмечать письма прочитанными или непрочитанными
plugins-writes-star = Помечать письма звёздочкой
plugins-writes-label = Добавлять ярлыки к письмам
plugins-writes-note = Дописывать заметки к письмам
plugins-writes-compose = Писать в создаваемое письмо
plugins-connects-to = Подключаться к { $hosts }
plugins-accounts = Учётные записи, которые он видит
plugins-settings = Настройки
plugins-edit-settings = Изменить настройки
plugins-save = Сохранить
plugins-cancel = Отмена
plugins-settings-saved = Настройки сохранены.
plugins-secret-saved = Сохранено
plugins-not-set = Не задано
plugins-setting-too-long = Эта настройка слишком длинная.
plugins-remove = Удалить
plugins-remove-title = Удалить { $name }?
plugins-remove-body = Его настройки и всё, что он сохранил на этом устройстве, тоже будут удалены.
plugins-panel-empty = Для этого письма показать нечего.
plugins-try-again = Повторить
plugins-turned-off = Ваша организация отключила плагины.
plugins-not-installed = Плагин { $id } не установлен.
plugins-not-allowed = { $name } не разрешён на этом устройстве.
plugins-not-for-account = { $name } не может видеть почту этой учётной записи.
plugins-changed-while-read = { $name } изменился во время чтения. Попробуйте ещё раз.
plugins-bad-answer = { $name } ответил тем, что Picacho не может использовать.
plugins-too-much-work = { $name } работал слишком долго и был остановлен.
plugins-failed = { $name } остановился с ошибкой.
plugins-not-a-package = Это не пакет плагина. Нужны plugin.json и plugin.wasm.
plugins-package-too-large = Этот плагин слишком большой.
plugins-bad-manifest = Его plugin.json нельзя использовать: { $why }
plugins-bad-module = Его plugin.wasm нельзя запустить: { $why }
