# Picacho in Brazilian Portuguese: a community translation of locales/en/datetime.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

datetime-type-a-time-tmrw-at-6 = Digite um horário: amanhã às 6, sex que vem 9h, em 2 h…

datetime-the-first-time-of-a-repeating = { $when } · a primeira vez de um horário recorrente ({ $repeat })

datetime-not-a-time-picacho-can-read = Não é um horário que o Picacho consiga ler. Tente “amanhã às 6”.

datetime-choose-a-time-in-the-future = Escolha um horário no futuro.

datetime-that-time-doesnt-exist-here-the = Esse horário não existe aqui (mudança de horário). Escolha outro.

datetime-mo = Seg

datetime-tu = Ter

datetime-we = Qua

datetime-th = Qui

datetime-fr = Sex

datetime-sa = Sáb

datetime-su = Dom

datetime-cancel = Cancelar

datetime-repeat = { $unit ->
        [minute] { $interval ->
            [1] todo minuto
           *[other] a cada { $interval } minutos
        }
        [hour] { $interval ->
            [1] toda hora
           *[other] a cada { $interval } horas
        }
        [day] { $interval ->
            [1] todo dia
           *[other] a cada { $interval } dias
        }
        [week] { $interval ->
            [1] toda semana
           *[other] a cada { $interval } semanas
        }
        [month] { $interval ->
            [1] todo mês
           *[other] a cada { $interval } meses
        }
       *[year] { $interval ->
            [1] todo ano
           *[other] a cada { $interval } anos
        }
    }

datetime-repeat-on-days = { $repeat } em { $days }
