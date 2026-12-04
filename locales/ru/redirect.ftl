# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

redirect-title = Перенаправить сообщение

redirect-menu = Перенаправить…

redirect-send = Перенаправить

redirect-to-placeholder = Кому: адреса через запятую

redirect-explained = Сообщение уходит как есть: от { $sender }, с темой, текстом и вложениями без изменений. Новые получатели видят, что вы его перенаправили, а ответы идут { $sender }.

redirect-service-cant = { $service } не умеет перенаправлять сообщения как есть, поэтому это отправляется вложением нового сообщения от вас.

redirect-stays-encrypted = Это сообщение зашифровано для вас: при перенаправлении как есть новые получатели не смогут его прочитать.

redirect-account-gone = Учётной записи этого сообщения больше нет в Picacho.

redirect-redirecting = { $count ->
        [1] Перенаправление на { $to }
       *[other] Перенаправление на адреса ({ $count }): { $to }
    }

redirect-sent = { $count ->
        [1] Перенаправлено на { $to }
       *[other] Перенаправлено на адреса ({ $count }): { $to }
    }

redirect-sent-as-attachment = { $count ->
        [1] Отправлено на { $to } вложением
       *[other] Отправлено вложением на адреса ({ $count }): { $to }
    }

redirect-canceled = Перенаправление отменено

redirect-failed = Не удалось перенаправить: { $error }
