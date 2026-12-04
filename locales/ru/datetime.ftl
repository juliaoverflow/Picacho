# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

datetime-type-a-time-tmrw-at-6 = Введите время: завтра в 6, в пятницу в 9, через 2 часа…

datetime-the-first-time-of-a-repeating = { $when } · первый раз из повторяющихся ({ $repeat })

datetime-not-a-time-picacho-can-read = Picacho не может распознать это время. Попробуйте «завтра в 6».

datetime-choose-a-time-in-the-future = Выберите время в будущем.

datetime-that-time-doesnt-exist-here-the = Такого времени здесь нет (переход на другое время). Выберите другое.

datetime-mo = Пн

datetime-tu = Вт

datetime-we = Ср

datetime-th = Чт

datetime-fr = Пт

datetime-sa = Сб

datetime-su = Вс

datetime-cancel = Отмена

datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] каждую минуту
            [one] каждые { $interval } минуту
            [few] каждые { $interval } минуты
            [many] каждые { $interval } минут
           *[other] каждые { $interval } минуты
        }
        [hour] { $interval ->
            [1] каждый час
            [one] каждые { $interval } час
            [few] каждые { $interval } часа
            [many] каждые { $interval } часов
           *[other] каждые { $interval } часа
        }
        [day] { $interval ->
            [1] каждый день
            [one] каждые { $interval } день
            [few] каждые { $interval } дня
            [many] каждые { $interval } дней
           *[other] каждые { $interval } дня
        }
        [week] { $interval ->
            [1] каждую неделю
            [one] каждые { $interval } неделю
            [few] каждые { $interval } недели
            [many] каждые { $interval } недель
           *[other] каждые { $interval } недели
        }
        [month] { $interval ->
            [1] каждый месяц
            [one] каждые { $interval } месяц
            [few] каждые { $interval } месяца
            [many] каждые { $interval } месяцев
           *[other] каждые { $interval } месяца
        }
       *[year] { $interval ->
            [1] каждый год
            [one] каждые { $interval } год
            [few] каждые { $interval } года
            [many] каждые { $interval } лет
           *[other] каждые { $interval } года
        }
    }

datetime-repeat-on-days = { $repeat }: { $days }
