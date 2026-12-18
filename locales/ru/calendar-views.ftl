# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

calendar-views-last = Последний

calendar-views-mon = Пн

calendar-views-tue = Вт

calendar-views-wed = Ср

calendar-views-thu = Чт

calendar-views-fri = Пт

calendar-views-sat = Сб

calendar-views-sun = Вс

calendar-views-day = День

calendar-views-weekday = Будний день

calendar-views-weekend-day = Выходной день

calendar-views-15-or-1-for-last-day = 15 (или -1 для последнего дня)

calendar-views-say-how-many-times-it-repeats = Укажите, сколько раз повторять

calendar-views-type-the-last-date-as-2027 = Введите последнюю дату в виде 2027-06-30

calendar-views-type-day-numbers-from-1-to = Введите номера дней от 1 до 31 (или -1 для последнего дня)

calendar-views-custom-repeat = Свой повтор…

calendar-views-daily = Ежедневно

calendar-views-weekly = Еженедельно

calendar-views-monthly = Ежемесячно

calendar-views-yearly = Ежегодно

calendar-views-on-day-of-month = В день месяца

calendar-views-on-the-nth-weekday = В N-й день недели

calendar-views-never = Никогда

calendar-views-after-a-number-of-times = После нескольких повторов

calendar-views-on-a-date = В дату

calendar-views-repeats = Повторяется

calendar-views-every = Каждые

calendar-views-on = В

calendar-views-in = В

calendar-views-day-s = дн.

calendar-views-ends = Заканчивается

calendar-views-use-this-repeat = Использовать этот повтор

calendar-views-cancel = Отмена

calendar-views-agenda = Повестка

calendar-views-week = Неделя

calendar-views-month = Месяц

calendar-views-multi-week = 4 недели

calendar-views-year = Год

calendar-views-by-calendar = По календарям

calendar-views-today = Сегодня

calendar-views-more = ещё { $more }

calendar-views-all-day = Весь день

calendar-views-calendar = Календарь

calendar-views-contacts = Контакты

calendar-views-tasks = Задачи

calendar-views-back-to-mail = @Назад к почте

calendar-views-jan = янв

calendar-views-feb = фев

calendar-views-mar = мар

calendar-views-apr = апр

calendar-views-may = май

calendar-views-jun = июн

calendar-views-jul = июл

calendar-views-aug = авг

calendar-views-sep = сен

calendar-views-oct = окт

calendar-views-nov = ноя

calendar-views-dec = дек

calendar-views-first = 1-й

calendar-views-second = 2-й

calendar-views-third = 3-й

calendar-views-fourth = 4-й

calendar-views-day-with-events = { $count ->
        [one] { $day }, { $count } событие
        [few] { $day }, { $count } события
        [many] { $day }, { $count } событий
       *[other] { $day }, { $count } события
    }

calendar-views-previous = Назад

calendar-views-next = Вперёд

calendar-views-tomorrow = Завтра

calendar-views-calendar-settings = Настройки календаря

calendar-views-done = Готово

calendar-views-connect-a-calendar = Подключить календарь

calendar-views-calendars-shown = Показанные календари

calendar-views-print = Печать

calendar-views-event-moved = Событие перенесено

calendar-views-event-moved-and-told = { $n ->
        [one] Событие перенесено, { $n } гость уведомлён
        [few] Событие перенесено, { $n } гостя уведомлены
        [many] Событие перенесено, { $n } гостей уведомлены
       *[other] Событие перенесено, { $n } гостя уведомлены
    }

calendar-views-focus-on = Фокус: { $title }
calendar-views-focus-from-email = Время для письма от { $from }, { $when }.
calendar-views-focus-for-task = Время для задачи «{ $task }».
calendar-views-focus-too-far = Время можно забронировать только в пределах пяти лет.
calendar-views-focus-added = { $count ->
        [one] Время забронировано, { $when }
        [few] Забронировано { $count } блока, с { $when }
        [many] Забронировано { $count } блоков, с { $when }
       *[other] Забронировано { $count } блока, с { $when }
    }
calendar-views-focus-gone = Этого письма или задачи больше нет.
calendar-views-no-free-time = В ближайшие две недели в рабочее время нет свободного времени.
calendar-views-no-calendar-for-focus = Чтобы бронировать время, подключите календарь, в который можно добавлять события.
calendar-views-task-gone = Эта задача выполнена или удалена.
calendar-views-open-task = Открыть задачу
calendar-views-block-time = Забронировать время для этого
calendar-views-block-time-for = Забронировать время для «{ $title }»
calendar-views-blocked = Забронировано: { $when }
calendar-views-plan = План
calendar-views-plan-tip = Письма и задачи, для которых нужно время
calendar-views-to-schedule = Запланировать
calendar-views-plan-mail = Отмеченные и непрочитанные
calendar-views-plan-hint = Перетащите письмо или задачу в календарь, чтобы забронировать для них время.
calendar-views-plan-hint-touch = Нажмите на календарь рядом с письмом или задачей, чтобы забронировать для них время.
calendar-views-plan-empty = Планировать нечего: отметьте письмо или добавьте задачу.
calendar-views-refresh-planner = Обновить
calendar-views-hide-planner = Скрыть планировщик
calendar-views-time-zones = Часовые пояса
calendar-views-second-zone = Второй часовой пояс
calendar-views-second-zone-hint = Город или пояс, например Tokyo или Europe/Berlin
calendar-views-second-zone-unknown = Такой часовой пояс неизвестен. Введите город, например Tokyo, или пояс, например Asia/Tokyo.
calendar-views-second-zone-shown = { $zone } показан рядом с вашим временем.
calendar-views-show-zone = Показать
calendar-views-remove-zone = Убрать
calendar-views-zone-changes = Разница во времени меняется { $day }; рядом показаны часы на { $shown }.

calendar-views-travel = { $minutes } мин в пути

calendar-views-calendar-system = Календарь

calendar-views-calendar-name = { $calendar ->
    [gregorian] Григорианский
    [chinese] Китайский
    [dangi] Корейский
    [hebrew] Еврейский
    [islamic-civil] Исламский
    [islamic-umalqura] Исламский (Умм аль-Кура)
    [persian] Персидский
    [ethiopic] Эфиопский
    [coptic] Коптский
    [indian] Индийский
    [julian] Юлианский
   *[other] { $calendar }
}

calendar-views-month-numbers-hint = 5 или 5L для високосного месяца

calendar-views-type-month-numbers = Введите номера месяцев, например 5 или 5L

calendar-views-when-the-date-doesnt-exist = Если такой даты нет

calendar-views-skip-it = Пропустить

calendar-views-day-before = За день до

calendar-views-day-after = На следующий день
