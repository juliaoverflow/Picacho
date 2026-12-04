# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

later-snoozing-needs-mail-kept-on-the = Для откладывания почта должна храниться на сервере (IMAP).

later-snooze-until = Отложить до

later-snoozed-messages-until = { $count ->
        [1] Отложено до { $when }
        [one] Отложено { $count } сообщение до { $when }
        [few] Отложено { $count } сообщения до { $when }
        [many] Отложено { $count } сообщений до { $when }
       *[other] Отложено { $count } сообщения до { $when }
    }

later-couldnt-snooze = Не удалось отложить: { $e }

later-back-from-snooze = Возвращено из отложенных: { $subject }

later-snoozed-messages-are-back-in-the = Отложенных сообщений, вернувшихся во входящие: { $count }

later-couldnt-bring-back-snoozed-mail = Не удалось вернуть отложенную почту: { $e }

later-unsnooze = Вернуть из отложенных

later-snooze-until-another-time = @Отложить до другого времени

later-snoozed-until-it-comes-back-to = Отложено до { $when }. Оно вернётся во входящие непрочитанным.

later-searching-on-the-server = Поиск на сервере: { $mailbox_label }…

later-try-again = Повторить

later-the-newest-of-matches-on-the = Новейшие { $newest } из { $total } найденных на сервере

later-no-matches-on-the-server = На сервере ничего не найдено

later-matches-on-the-server = Найдено на сервере: { $shown }

later-show-local-matches = Показать локальные совпадения

later-only-mail-on-this-computer-is = Поиск идёт только по почте на этом устройстве.

later-search-gmail = Искать в Gmail · ↩

later-search-the-server = Искать на сервере · ↩

later-show-all-mail = Показать всю почту

later-searches-on-the-server-look-in-an-accounts-folders = Поиски, сохранённые на сервере, работают в папках одной учётной записи: сначала откройте одну из них или «Вся почта» этой учётной записи.

later-running-a-search-kept-on-the-server = Выполнение «{ $name }» в { $mailbox_label } на сервере…

later-a-search-kept-on-the-server-found-nothing = «{ $name }» на сервере здесь ничего не находит

later-the-newest-a-search-kept-on-the-server-found = Новейшие { $newest } из { $total } сообщений, найденных «{ $name }» на сервере

later-what-a-search-kept-on-the-server-found = Сообщений, найденных «{ $name }» на сервере: { $shown }

later-dont-send = Не отправлять

later-send-receipt = Отправить уведомление

later-asks-to-be-told-when-youve = { $sender } просит сообщить, когда вы прочитаете это сообщение.

later-asks-that-be-told-when-youve = { $sender } просит сообщить адресу { $receipt_to }, когда вы прочитаете это сообщение.

later-read-receipt-sent = Уведомление о прочтении отправлено

later-the-read-receipt-wasnt-sent = Уведомление о прочтении не отправлено: { $e }

later-the-originals-attachments-couldnt-be-added = Не удалось добавить вложения оригинала: { $e }
